//! What a proposed text adds that the author has ruled out, found before she sees it and with no model:
//! a phrase of a version a plot decision replaced, a form she forbids, a dialogue form outside the
//! work's dialect and a word past its limit for a part. What the replaced text already had is not the
//! proposal's fault. The first time, the agent is told and may correct it; the same text sent again goes
//! through, since she may have asked for exactly that, and she is told on the card.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use rmcp::model::{CallToolResult, ContentBlock};
use vivarium_core::{
    Caps, CommentProse, Document, Kit, StyleKind, dialect_slips, find_retired, markdown_prose,
    split, style_findings,
};

use crate::engine::lock;
use crate::store::{Directory, hash};

/// How the refusal of a first attempt starts: it is no failure of the run, which may send it again.
const ASKS_AGAIN: &str = "Check before proposing: ";

/// The proposals a run has been warned about once, by the hash of what each says and where.
#[derive(Default)]
pub(super) struct Seen(Mutex<BTreeSet<String>>);

/// What the author has ruled out in a work.
pub(super) struct Rules {
    /// The plot decisions in force: each name with the phrases of the version it replaced. One the author
    /// keeps from the team has no name here.
    decisions: Vec<(Option<String>, Vec<String>)>,
    /// Her caps, when the text is prose of a part.
    caps: Option<Caps>,
}

/// What a proposal adds: faults that hold it once, and notes that only tell the agent.
#[derive(Default)]
pub(super) struct Check {
    faults: Vec<Fault>,
    notes: Vec<String>,
}

enum Fault {
    Retired {
        phrase: String,
        /// None when the author keeps the decision from the team.
        decision: Option<String>,
    },
    Forbidden(String),
    Dialect {
        form: String,
        instead: Option<String>,
    },
    Limit {
        word: String,
        count: usize,
        most: usize,
    },
}

impl Fault {
    /// For the model, in English. Nothing of a decision the author keeps from the team.
    fn said(&self) -> Option<String> {
        Some(match self {
            Self::Retired { phrase, decision } => {
                let decision = decision.as_ref()?;
                format!(
                    "«{phrase}» is told in the version that decision «{decision}» replaced; tell the version that holds"
                )
            }
            Self::Forbidden(word) => format!("«{word}» is a form the author forbids; leave it out"),
            Self::Dialect { form, instead } => {
                let instead = instead
                    .as_ref()
                    .map_or_else(String::new, |word| format!(", such as «{word}»"));
                format!(
                    "«{form}» is a dialogue form outside the work's dialect; use the dialect's{instead}"
                )
            }
            Self::Limit { word, count, most } => format!(
                "«{word}» would be used {count} times in the part and her limit is {most}; use it less"
            ),
        })
    }

    /// For the author, on the card.
    fn told(&self) -> String {
        match self {
            Self::Retired {
                phrase,
                decision: Some(decision),
            } => format!("«{phrase}» cuenta la versión que la decisión «{decision}» sustituyó"),
            // The card's words can come back to the team: they do not name the decision.
            Self::Retired { phrase, .. } => format!(
                "«{phrase}» cuenta una versión que ya cambiaste, en una decisión que no va al equipo"
            ),
            Self::Forbidden(word) => format!("«{word}» está entre las formas que prohíbes"),
            Self::Dialect { form, .. } => {
                format!("«{form}» queda fuera del dialecto de los diálogos de esta obra")
            }
            Self::Limit { word, count, most } => {
                format!("«{word}» quedaría {count} veces en la parte y tu límite es {most}")
            }
        }
    }
}

/// Whether a refusal only asks the agent to look again.
pub(super) fn asks_again(result: &CallToolResult) -> bool {
    result.is_error == Some(true)
        && result.content.iter().any(
            |block| matches!(block, ContentBlock::Text(text) if text.text.starts_with(ASKS_AGAIN)),
        )
}

impl Seen {
    /// The warning the card carries, if any, or what to tell the agent the first time `text` is
    /// proposed for `target`.
    pub(super) fn judge(
        &self,
        target: &str,
        text: &str,
        check: &Check,
    ) -> Result<Option<String>, String> {
        let said: Vec<String> = check.faults.iter().filter_map(Fault::said).collect();
        let proposal = hash(format!("{target}\0{}", text.trim()).as_bytes());
        if !said.is_empty() && lock(&self.0).insert(proposal) {
            return Err(format!(
                "{ASKS_AGAIN}the text adds what the author has ruled out: {}. Correct it and propose again. If the author asked for exactly this text, send the same text again and she will be warned.",
                said.join("; ")
            ));
        }
        Ok(check.warning())
    }

    /// Another process starts: it has been told nothing yet.
    pub(super) fn clear(&self) {
        lock(&self.0).clear();
    }
}

impl Check {
    /// What the author is told on the card, if anything.
    fn warning(&self) -> Option<String> {
        let told: Vec<String> = self.faults.iter().map(Fault::told).collect();
        (!told.is_empty()).then(|| format!("Ojo: {}.", told.join("; ")))
    }
}

/// `answer` with what the agent should weigh but is no reason to hold the proposal.
pub(super) fn noted(answer: &str, check: &Check) -> String {
    if check.notes.is_empty() {
        answer.to_owned()
    } else {
        format!("{answer}. Note: {}.", check.notes.join("; "))
    }
}

/// The rationale with the warning as its last paragraph.
pub(super) fn warned(rationale: &str, warning: Option<String>) -> String {
    match warning {
        Some(warning) => format!("{}\n\n{warning}", rationale.trim_end()),
        None => rationale.to_owned(),
    }
}

/// The retired phrases only: what a document that is not prose of a part is held to.
pub(super) fn decided(work: &Directory, kit: &Kit) -> Rules {
    let decisions = crate::kit::decisions(kit).map_or_else(Vec::new, |config| {
        let kept = crate::decisions::kept_entries(work, &config);
        crate::decisions::plot_decisions(work, &config)
            .into_iter()
            .filter(|found| !found.retired && !found.retired_phrases.is_empty())
            .map(|found| {
                let kept_back = kept.contains(&found.id);
                ((!kept_back).then_some(found.name), found.retired_phrases)
            })
            .collect()
    });
    Rules {
        decisions,
        caps: None,
    }
}

/// Everything the prose of a part is held to.
pub(super) fn prose(work: &Directory, kit: &Kit) -> Rules {
    Rules {
        caps: work
            .path()
            .parent()
            .map(|space| crate::style::caps_of(space, work.path())),
        ..decided(work, kit)
    }
}

/// The saved text with `replacement` where `quote` is, as accepting it would leave it.
pub(super) fn spliced(source: &str, verse: bool, quote: &str, replacement: &str) -> Option<String> {
    let document = Document::parse_as(source.to_owned(), verse);
    let text = CommentProse::new(&document);
    text.proposal_range(quote)
        .and_then(|range| text.splice(range, replacement))
        .map(|next| next.source().to_owned())
        .or_else(|| {
            source
                .contains(quote)
                .then(|| source.replacen(quote, replacement, 1))
        })
}

impl Rules {
    /// What `after` adds over `before`: both are the replaced text and its replacement, or the whole
    /// part before and after the change when the caps of a part apply.
    pub(super) fn added(&self, before: &str, after: &str) -> Check {
        let mut check = Check::default();
        self.retired(before, after, &mut check);
        if let Some(caps) = &self.caps {
            let (old, new) = (
                Document::parse(before.to_owned()),
                Document::parse(after.to_owned()),
            );
            style(caps, &old, &new, &mut check);
            dialect(caps, &old, &new, &mut check);
        }
        check
    }

    fn retired(&self, before: &str, after: &str, check: &mut Check) {
        let (old, new) = (
            markdown_prose(split(before).body),
            markdown_prose(split(after).body),
        );
        for (decision, phrases) in &self.decisions {
            let had = find_retired(&old, phrases);
            let has = find_retired(&new, phrases);
            for phrase in phrases {
                let count = |hits: &[vivarium_core::RetiredHit]| {
                    hits.iter().filter(|hit| hit.phrase == *phrase).count()
                };
                if count(&has) > count(&had) {
                    check.faults.push(Fault::Retired {
                        phrase: phrase.clone(),
                        decision: decision.clone(),
                    });
                }
            }
        }
    }
}

/// How much a text has of each thing it goes past a cap with.
fn measured(document: &Document, caps: &Caps) -> BTreeMap<(u8, String), (usize, usize)> {
    let mut found: BTreeMap<(u8, String), (usize, usize)> = BTreeMap::new();
    for finding in style_findings(document, caps) {
        let kind = match finding.kind {
            StyleKind::Forbidden => 0,
            StyleKind::Limit => 1,
            StyleKind::MeanSentence => 2,
            StyleKind::Comparison => 3,
            StyleKind::Chained => continue,
        };
        let entry = found
            .entry((kind, finding.term.unwrap_or_default()))
            .or_insert((0, finding.limit));
        // A forbidden form counts sentence by sentence; the others carry the part's total.
        entry.0 = if kind == 0 {
            entry.0 + finding.count
        } else {
            finding.count
        };
    }
    found
}

fn style(caps: &Caps, old: &Document, new: &Document, check: &mut Check) {
    let had = measured(old, caps);
    for (key, (count, most)) in measured(new, caps) {
        if had.get(&key).is_some_and(|(before, _)| *before >= count) {
            continue;
        }
        match key {
            (0, word) => check.faults.push(Fault::Forbidden(word)),
            (1, word) => check.faults.push(Fault::Limit { word, count, most }),
            (2, _) => check.notes.push(format!(
                "with this change the part's mean sentence has {count} words, over her cap of {most}"
            )),
            _ => check.notes.push(format!(
                "with this change the part has {count} comparisons, over her cap of {most}"
            )),
        }
    }
}

fn dialect(caps: &Caps, old: &Document, new: &Document, check: &mut Check) {
    let Some(dialect) = caps.dialect else {
        return;
    };
    let mut had: BTreeMap<String, usize> = BTreeMap::new();
    for slip in dialect_slips(old, dialect) {
        *had.entry(slip.form.to_lowercase()).or_default() += 1;
    }
    let mut told = BTreeSet::new();
    for slip in dialect_slips(new, dialect) {
        let form = slip.form.to_lowercase();
        let left = had.entry(form.clone()).or_default();
        if *left > 0 {
            *left -= 1;
        } else if told.insert(form) {
            check.faults.push(Fault::Dialect {
                form: slip.form,
                instead: slip.suggestion,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Rules {
        Rules {
            decisions: vec![(
                Some("Nora espera sola".to_owned()),
                vec!["Iris esperaba con Nora".to_owned()],
            )],
            caps: Some(Caps {
                forbidden: vec!["de repente".to_owned()],
                limits: vec![("muelle".to_owned(), 1)],
                dialect: Some(vivarium_core::Dialect::Neutral),
                sentence_mean: Some(6),
                ..Caps::default()
            }),
        }
    }

    fn said(before: &str, after: &str) -> String {
        rules().added(before, after).warning().unwrap_or_default()
    }

    #[test]
    fn a_decision_marked_to_stay_is_watched_without_its_name()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        std::fs::create_dir_all(folder.path().join("notebook/decisions"))?;
        std::fs::write(
            folder.path().join("notebook/decisions/pozo.md"),
            "---\ntype: Decision\ntitle: El pozo calla\nx-vivarium-context: never\n\
             x-vivarium-retired-phrases:\n  - el pozo cantaba\n---\nYa no.\n",
        )?;
        let kit = crate::kit::kit_data("long-form-narrative").ok_or("no kit")?;
        let work = Directory::open(folder.path())?;
        let added = decided(&work, &kit.kit).added("Nada.", "Allí el pozo cantaba.");
        let warning = added.warning().ok_or("the phrase is still watched")?;
        assert!(!warning.contains("calla"), "{warning}");
        Ok(())
    }

    #[test]
    fn each_kind_of_fault_the_proposal_adds_is_named_with_its_words() {
        let before = "Nora llegó al muelle.\n";
        let after =
            "De repente, iris esperaba con **Nora** en el muelle.\n\n—¿Vos venís al muelle?\n";
        let told = said(before, after);
        assert!(told.contains("«Iris esperaba con Nora»"), "{told}");
        assert!(told.contains("«Nora espera sola»"), "{told}");
        assert!(told.contains("«de repente»"), "{told}");
        assert!(told.contains("«Vos»"), "{told}");
        assert!(told.contains("«muelle» quedaría 2 veces"), "{told}");
    }

    #[test]
    fn what_the_replaced_text_already_had_is_not_the_proposals_fault() {
        let before = "De repente Iris esperaba con Nora en el muelle del muelle.\n\n—¿Vos?\n";
        let after =
            "De repente, Iris esperaba con Nora en el muelle del muelle, callada.\n\n—¿Vos?\n";
        assert_eq!(said(before, after), "");
    }

    #[test]
    fn a_long_sentence_is_a_note_and_never_a_refusal() {
        let check = rules().added(
            "Nora llegó.\n",
            "Nora llegó por fin a la orilla cuando ya nadie la esperaba allí.\n",
        );
        assert!(check.faults.is_empty());
        assert!(noted("staged", &check).contains("mean sentence has 13 words"));
    }

    #[test]
    fn a_decision_kept_from_the_team_warns_her_and_says_nothing_to_the_agent() {
        let mut rules = rules();
        rules.decisions[0].0 = None;
        let check = rules.added("", "Iris esperaba con Nora.");
        let judged = Seen::default().judge("a", "Iris esperaba con Nora.", &check);
        let warning = judged.unwrap_or_else(Some).unwrap_or_default();
        assert!(
            warning.starts_with("Ojo: «Iris esperaba con Nora»"),
            "{warning}"
        );
        assert!(!warning.contains("Nora espera sola"), "{warning}");
    }

    #[test]
    fn the_same_text_is_refused_once_and_then_goes_through_with_the_warning() {
        let seen = Seen::default();
        let check = rules().added("", "De repente.");
        let first = seen.judge("a", "De repente.", &check);
        assert!(first.is_err_and(|why| why.starts_with(ASKS_AGAIN)));
        let second = seen.judge("a", "De repente. ", &check);
        assert_eq!(
            second,
            Ok(Some(
                "Ojo: «de repente» está entre las formas que prohíbes.".to_owned()
            ))
        );
        assert!(seen.judge("a", "De repente, no.", &check).is_err());
    }
}
