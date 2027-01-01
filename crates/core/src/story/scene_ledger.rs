//! The knowledge ledger by scene: who may use a nickname and who may refer to a fact, since which
//! scene, checked against who is speaking.
//!
//! The speaker of a line comes from the dash dialogue the author writes, never from a guess about the
//! story: the character named beside a speech verb in the tag («—Ven —dijo Theo—»), or, when the
//! paragraph has no tag, the character the narration just before the dash names («Theo la miró. —Ven.»).
//! A line whose speaker is not named that way has no speaker, and no warning is made about it; the
//! cases this cannot reach are for the AI check to propose.
//!
//! What counts as a dash, a speech verb or a word that marks the one spoken to comes from the kit.

use unicode_segmentation::UnicodeSegmentation;

use crate::base::letters::exact;
use crate::language::mentions::MentionNames;
use crate::text::markdown_context::markdown_prose;

/// A place in the telling: the part's position among the parts, and the scene's position in it.
pub type Spot = (usize, usize);

/// How the kit writes dialogue.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DialogueRules {
    /// The characters that open and close a spoken line (the dashes).
    pub dashes: Vec<char>,
    /// The verbs that say who is speaking («dijo»).
    pub speech_verbs: Vec<String>,
    /// The small words that make the next name the one spoken to, not the speaker («a», «para»).
    pub addressee: Vec<String>,
}

/// A character who uses a nickname or knows a fact, and since where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Since {
    /// The character's root.
    pub who: String,
    /// Since which scene; none for always.
    pub since: Option<Spot>,
}

/// A nickname that only some characters use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliasRule {
    /// The nickname.
    pub alias: String,
    /// The root it names.
    pub owner: String,
    /// Who uses it, and since where.
    pub users: Vec<Since>,
}

/// A fact some characters know since a scene.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactRule {
    /// The fact's root.
    pub fact: String,
    /// The names the text uses for it.
    pub names: Vec<String>,
    /// Who knows it, and since where.
    pub knows: Vec<Since>,
    /// Who the author says does not know it.
    pub unaware: Vec<String>,
}

/// A line of dialogue and who says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// What is said.
    pub speech: String,
    /// The root of the character who says it, when the text names them.
    pub speaker: Option<String>,
    /// The root of the character the line is said to, when the tag names them after a small word
    /// that marks the one spoken to («dijo Nora a Theo»).
    pub addressee: Option<String>,
}

/// What the ledger finds wrong in a scene.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerIssue {
    /// A character uses a nickname that is not theirs to use (yet).
    RestrictedAlias {
        alias: String,
        owner: String,
        speaker: String,
        sentence: String,
    },
    /// A character refers to a fact before the scene where they learn it, or when nobody told them.
    UnknownFact {
        fact: String,
        speaker: String,
        /// The name the line used.
        name: String,
        sentence: String,
        /// Where they learn it; none when the author says they do not know it.
        learns: Option<Spot>,
    },
}

/// The ledger, ready to read many scenes.
pub struct Ledger {
    speakers: MentionNames,
    alias_names: MentionNames,
    fact_names: MentionNames,
    aliases: Vec<AliasRule>,
    facts: Vec<FactRule>,
    rules: DialogueRules,
}

impl Ledger {
    /// Prepares the ledger from the characters (root id and name, one pair per name or alias that can
    /// be a speaker), the restricted nicknames and the facts.
    #[must_use]
    pub fn new<'a>(
        characters: impl IntoIterator<Item = (&'a str, &'a str)>,
        aliases: Vec<AliasRule>,
        facts: Vec<FactRule>,
        rules: DialogueRules,
    ) -> Self {
        let alias_keys: Vec<String> = (0..aliases.len()).map(|i| i.to_string()).collect();
        let alias_names = MentionNames::new(
            aliases
                .iter()
                .zip(&alias_keys)
                .map(|(rule, key)| (key.as_str(), rule.alias.as_str())),
        );
        let mut fact_pairs: Vec<(String, &str)> = Vec::new();
        for (at, fact) in facts.iter().enumerate() {
            for name in &fact.names {
                fact_pairs.push((at.to_string(), name.as_str()));
            }
        }
        let fact_names =
            MentionNames::new(fact_pairs.iter().map(|(key, name)| (key.as_str(), *name)));
        Self {
            speakers: MentionNames::new(characters),
            alias_names,
            fact_names,
            aliases,
            facts,
            rules,
        }
    }

    /// The nicknames and facts of the scene that the speakers have no right to, in reading order.
    #[must_use]
    pub fn check(&self, scene: &str, at: Spot) -> Vec<LedgerIssue> {
        let mut issues = Vec::new();
        for line in dialogue(scene, &self.speakers, &self.rules) {
            if let Some(speaker) = line.speaker.as_deref() {
                self.aliases_in(&line, speaker, at, &mut issues);
                self.facts_in(&line, speaker, at, &mut issues);
            }
        }
        issues
    }

    fn aliases_in(&self, line: &Line, speaker: &str, at: Spot, issues: &mut Vec<LedgerIssue>) {
        let mut said: Vec<&str> = Vec::new();
        for found in self.alias_names.appearances(&line.speech) {
            if said.contains(&found.root) {
                continue;
            }
            said.push(found.root);
            let rule = found
                .root
                .parse::<usize>()
                .ok()
                .and_then(|i| self.aliases.get(i));
            if let Some(rule) = rule.filter(|rule| !alias_allowed(rule, speaker, at)) {
                issues.push(LedgerIssue::RestrictedAlias {
                    alias: rule.alias.clone(),
                    owner: rule.owner.clone(),
                    speaker: speaker.to_owned(),
                    sentence: found.sentence.to_owned(),
                });
            }
        }
    }

    fn facts_in(&self, line: &Line, speaker: &str, at: Spot, issues: &mut Vec<LedgerIssue>) {
        let mut named: Vec<&str> = Vec::new();
        for found in self.fact_names.appearances(&line.speech) {
            if named.contains(&found.root) {
                continue;
            }
            named.push(found.root);
            let fact = found
                .root
                .parse::<usize>()
                .ok()
                .and_then(|i| self.facts.get(i));
            let Some(fact) = fact.filter(|fact| fact.fact != speaker) else {
                continue;
            };
            if let Some(learns) = not_yet(fact, speaker, at) {
                issues.push(LedgerIssue::UnknownFact {
                    fact: fact.fact.clone(),
                    speaker: speaker.to_owned(),
                    name: line.speech[found.range.clone()].to_owned(),
                    sentence: found.sentence.to_owned(),
                    learns,
                });
            }
        }
    }
}

fn alias_allowed(rule: &AliasRule, speaker: &str, at: Spot) -> bool {
    rule.owner == speaker
        || rule.users.is_empty()
        || rule
            .users
            .iter()
            .any(|user| user.who == speaker && user.since.is_none_or(|since| at >= since))
}

/// `Some(learns)` when the speaker should not refer to the fact at `at`: where they learn it, or none
/// when the author says they never do. `None` when they may, or when the author says nothing.
fn not_yet(fact: &FactRule, speaker: &str, at: Spot) -> Option<Option<Spot>> {
    let mine: Vec<&Since> = fact
        .knows
        .iter()
        .filter(|known| known.who == speaker)
        .collect();
    if mine
        .iter()
        .any(|known| known.since.is_none_or(|since| at >= since))
    {
        return None;
    }
    if let Some(first) = mine.iter().filter_map(|known| known.since).min() {
        return Some(Some(first));
    }
    fact.unaware
        .iter()
        .any(|who| who == speaker)
        .then_some(None)
}

/// The spoken lines of a scene's prose and who says each.
#[must_use]
pub fn dialogue(scene: &str, speakers: &MentionNames, rules: &DialogueRules) -> Vec<Line> {
    let prose = markdown_prose(scene);
    prose
        .lines()
        .flat_map(|paragraph| paragraph_lines(paragraph, speakers, rules))
        .collect()
}

fn is_dash(rules: &DialogueRules, c: char) -> bool {
    rules.dashes.contains(&c)
}

fn paragraph_lines(paragraph: &str, speakers: &MentionNames, rules: &DialogueRules) -> Vec<Line> {
    let paragraph = paragraph.trim();
    let Some((first, dash)) = paragraph.char_indices().find(|(_, c)| is_dash(rules, *c)) else {
        return Vec::new();
    };
    let lead = &paragraph[..first];
    let rest = &paragraph[first + dash.len_utf8()..];
    let mut speeches = Vec::new();
    let mut tags = Vec::new();
    let mut speaking = true;
    for segment in rest.split(|c| is_dash(rules, c)) {
        if speaking {
            if segment
                .trim()
                .trim_matches(|c: char| c.is_ascii_punctuation() || matches!(c, '¿' | '¡' | '…'))
                .is_empty()
            {
                continue;
            }
            speeches.push(
                segment
                    .trim()
                    .trim_start_matches(['.', ',', ';', ':'])
                    .trim_start(),
            );
        } else {
            tags.push(segment.trim());
        }
        speaking = !speaking;
    }
    let speaker = tags
        .iter()
        .find_map(|tag| tag_speaker(tag, speakers, rules))
        .or_else(|| lead_speaker(lead, speakers, rules));
    let addressee = tags
        .iter()
        .find_map(|tag| tag_addressee(tag, speakers, rules))
        .filter(|root| speaker.as_ref() != Some(root));
    speeches
        .into_iter()
        .map(|speech| Line {
            speech: speech.to_owned(),
            speaker: speaker.clone(),
            addressee: addressee.clone(),
        })
        .collect()
}

/// The character a tag names as the one speaking: the one beside the speech verb, not the one spoken to.
fn tag_speaker(tag: &str, speakers: &MentionNames, rules: &DialogueRules) -> Option<String> {
    let words: Vec<(usize, &str)> = tag.unicode_word_indices().collect();
    let verb = words.iter().find_map(|(start, word)| {
        let word = exact(word);
        rules
            .speech_verbs
            .iter()
            .any(|verb| exact(verb) == word)
            .then_some(*start)
    });
    let candidates = candidates(tag, &words, speakers, rules);
    match verb {
        Some(at) => candidates
            .into_iter()
            .min_by_key(|(start, _)| start.abs_diff(at))
            .map(|(_, root)| root),
        None => {
            let mut roots: Vec<&String> = candidates.iter().map(|(_, root)| root).collect();
            roots.dedup();
            (roots.len() == 1).then(|| roots[0].clone())
        }
    }
}

/// The character a tag names as the one spoken to: the one a small word like «a» comes right before.
fn tag_addressee(tag: &str, speakers: &MentionNames, rules: &DialogueRules) -> Option<String> {
    let words: Vec<(usize, &str)> = tag.unicode_word_indices().collect();
    speakers.appearances(tag).into_iter().find_map(|found| {
        let before = words
            .iter()
            .rfind(|(start, word)| start + word.len() <= found.range.start);
        before
            .is_some_and(|(_, word)| {
                let word = exact(word);
                rules.addressee.iter().any(|marker| exact(marker) == word)
            })
            .then(|| found.root.to_owned())
    })
}

/// The character the narration before the first dash names as its subject.
fn lead_speaker(lead: &str, speakers: &MentionNames, rules: &DialogueRules) -> Option<String> {
    let sentence = lead
        .split_sentence_bounds()
        .map(str::trim)
        .filter(|sentence| !sentence.is_empty())
        .last()?;
    let words: Vec<(usize, &str)> = sentence.unicode_word_indices().collect();
    candidates(sentence, &words, speakers, rules)
        .into_iter()
        .map(|(_, root)| root)
        .next()
}

/// The characters a text names, with where each name starts, without the ones a small word marks as
/// the one spoken to.
fn candidates(
    text: &str,
    words: &[(usize, &str)],
    speakers: &MentionNames,
    rules: &DialogueRules,
) -> Vec<(usize, String)> {
    speakers
        .appearances(text)
        .into_iter()
        .filter(|found| {
            let before = words
                .iter()
                .rfind(|(start, word)| start + word.len() <= found.range.start);
            !before.is_some_and(|(_, word)| {
                let word = exact(word);
                rules.addressee.iter().any(|marker| exact(marker) == word)
            })
        })
        .map(|found| (found.range.start, found.root.to_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> DialogueRules {
        DialogueRules {
            dashes: vec!['—', '–'],
            speech_verbs: ["dijo", "preguntó", "susurró"].map(String::from).to_vec(),
            addressee: ["a", "para"].map(String::from).to_vec(),
        }
    }

    fn speakers() -> MentionNames {
        MentionNames::new([("iris", "Iris"), ("theo", "Theo"), ("nora", "Nora")])
    }

    fn speaker_of(text: &str) -> Vec<(String, Option<String>)> {
        dialogue(text, &speakers(), &rules())
            .into_iter()
            .map(|line| (line.speech, line.speaker))
            .collect()
    }

    #[test]
    fn the_speaker_is_the_character_beside_the_speech_verb() {
        assert_eq!(
            speaker_of("—Hola, Iris —dijo Theo—. ¿Vienes?"),
            [
                ("Hola, Iris".into(), Some("theo".into())),
                ("¿Vienes?".into(), Some("theo".into()))
            ]
        );
    }

    #[test]
    fn the_one_spoken_to_is_not_the_speaker() {
        assert_eq!(
            speaker_of("—Ven —dijo Nora a Theo."),
            [("Ven".into(), Some("nora".into()))]
        );
        assert_eq!(speaker_of("—Ven —le dijo a Theo."), [("Ven".into(), None)]);
    }

    #[test]
    fn the_one_a_small_word_marks_is_the_addressee() {
        let lines = dialogue("—Ven —dijo Nora a Theo.", &speakers(), &rules());
        assert_eq!(lines[0].speaker.as_deref(), Some("nora"));
        assert_eq!(lines[0].addressee.as_deref(), Some("theo"));
        let none = dialogue("—Ven —dijo Nora.", &speakers(), &rules());
        assert_eq!(none[0].addressee, None);
    }

    #[test]
    fn a_paragraph_without_a_tag_takes_the_character_the_narration_names() {
        assert_eq!(
            speaker_of("Theo la miró desde la puerta. —Ven aquí."),
            [("Ven aquí.".into(), Some("theo".into()))]
        );
        assert_eq!(speaker_of("—Ven aquí."), [("Ven aquí.".into(), None)]);
    }

    #[test]
    fn two_lines_with_a_tag_between_them_are_read_apart() {
        assert_eq!(
            speaker_of("—Ven. —Iris la miró—. —Ya voy."),
            [
                ("Ven.".into(), Some("iris".into())),
                ("Ya voy.".into(), Some("iris".into()))
            ]
        );
    }

    fn ledger() -> Ledger {
        Ledger::new(
            [("iris", "Iris"), ("theo", "Theo"), ("nora", "Nora")],
            vec![AliasRule {
                alias: "Ris".into(),
                owner: "iris".into(),
                users: vec![Since {
                    who: "theo".into(),
                    since: None,
                }],
            }],
            vec![FactRule {
                fact: "cartas".into(),
                names: vec!["las cartas".into(), "el fajo".into()],
                knows: vec![Since {
                    who: "nora".into(),
                    since: Some((1, 2)),
                }],
                unaware: vec!["iris".into()],
            }],
            rules(),
        )
    }

    #[test]
    fn a_nickname_only_its_users_say_is_found_in_anyone_elses_mouth() {
        let issues = ledger().check("—Ven, Ris —dijo Nora—.", (0, 0));
        assert_eq!(
            issues,
            [LedgerIssue::RestrictedAlias {
                alias: "Ris".into(),
                owner: "iris".into(),
                speaker: "nora".into(),
                sentence: "Ven, Ris".into()
            }]
        );
        assert!(ledger().check("—Ven, Ris —dijo Theo—.", (0, 0)).is_empty());
        assert!(
            ledger().check("—Soy Ris —dijo Iris—.", (0, 0)).is_empty(),
            "its owner"
        );
        assert!(
            ledger().check("La llamó Ris.", (0, 0)).is_empty(),
            "narration is not checked"
        );
        assert!(
            ledger().check("—Ven, Ris.", (0, 0)).is_empty(),
            "no speaker, no warning"
        );
    }

    #[test]
    fn a_fact_is_not_referred_to_before_the_scene_that_tells_it() {
        let before = ledger().check("—¿Qué hay en las cartas? —preguntó Nora—.", (1, 1));
        assert_eq!(before.len(), 1);
        assert!(matches!(
            &before[0],
            LedgerIssue::UnknownFact { learns: Some((1, 2)), name, .. } if name == "las cartas"
        ));
        assert!(
            ledger()
                .check("—¿Qué hay en las cartas? —preguntó Nora—.", (1, 2))
                .is_empty()
        );
        assert!(
            ledger()
                .check("—¿Qué hay en las cartas? —preguntó Nora—.", (2, 0))
                .is_empty()
        );
    }

    #[test]
    fn a_fact_nobody_told_a_character_is_found_when_the_author_says_so() {
        let found = ledger().check("—Dame el fajo —dijo Iris—.", (9, 9));
        assert!(
            matches!(&found[0], LedgerIssue::UnknownFact { learns: None, speaker, .. } if speaker == "iris")
        );
        assert!(
            ledger()
                .check("—Dame el fajo —dijo Theo—.", (0, 0))
                .is_empty(),
            "the author said nothing about Theo"
        );
    }

    #[test]
    fn a_fact_named_two_ways_in_one_line_is_one_issue() {
        let found = ledger().check("—Dame las cartas, el fajo de cartas —dijo Iris—.", (0, 0));
        assert_eq!(found.len(), 1, "{found:?}");
    }
}
