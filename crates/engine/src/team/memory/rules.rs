//! The rules of the author that her assistants are told, and the ones that wait for her.

use serde::Serialize;
use vivarium_core::{Learning, accept_preference, add_preference, preferences, proposal_from};

use crate::base::error::EngineError;
use crate::store::{Directory, Store};
use crate::team::memory::entries::AgentLayer;
use crate::team::memory::layers::Layers;
use crate::team::memory::records;
use crate::team::memory::tray::{self, Stored, TrayKind};
use crate::voice::preferences::{both, read_file, read_pending, start, write};

/// The rules a new proposal may not repeat: what the preference run is told and what its writer refuses.
#[derive(Default, Serialize)]
pub(crate) struct Known {
    /// Those she has.
    pub(crate) has: Vec<String>,
    /// Those that wait for her, in «Preferencias» or in her review tray.
    pub(crate) waiting: Vec<String>,
    /// Those she turned down.
    pub(crate) declined: Vec<String>,
}

impl Known {
    /// Whether `rule` says the same as one of them, whatever its case, punctuation or spacing.
    pub(crate) fn holds(&self, rule: &str) -> bool {
        let said = words(rule);
        [&self.has, &self.waiting, &self.declined]
            .into_iter()
            .flatten()
            .any(|known| words(known) == said)
    }
}

pub(crate) fn words(rule: &str) -> String {
    rule.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The rules the author's space holds, seen from `work`.
pub(crate) fn known_rules(work: &Directory) -> Known {
    let Ok(layers) = Layers::open(work) else {
        return Known::default();
    };
    let Some(space) = layers.directory(AgentLayer::Space) else {
        return Known::default();
    };
    let mut known = Known::default();
    let root = space.path();
    for rule in preferences(&both(&read_file(root), &read_pending(root))) {
        let list = if rule.proposed {
            &mut known.waiting
        } else {
            &mut known.has
        };
        list.push(rule.rule);
    }
    let tray = tray::waiting(&layers, AgentLayer::Space).into_iter();
    let tray = tray.filter(|item| item.kind == TrayKind::Preference);
    known.waiting.extend(tray.map(|item| item.text));
    known.declined = declined(space);
    known
}

pub(crate) fn declined(space: &Directory) -> Vec<String> {
    records::outcomes(space)
        .iter()
        .filter(|line| line["kind"] == "preference" && line["outcome"] == "rejected")
        .filter_map(|line| line["proposed"].as_str().map(str::to_owned))
        .collect()
}

/// The longest rule the review tray writes, in characters.
pub(crate) const RULE_LIMIT: usize = 300;

/// Writes a rule she accepted in the review tray into her preferences, as a proposal she accepts in
/// «Preferencias» is written: on its own, or as one more example of the accepted rule it resembles.
///
/// # Errors
/// When the rule says nothing or is too long, or the file cannot be written.
pub(crate) fn accept_rule(
    store: &mut Store,
    space: &Directory,
    item: &Stored,
    rule: &str,
    now: &str,
) -> Result<(), EngineError> {
    if rule.is_empty() || rule.contains('\n') || rule.chars().count() > RULE_LIMIT {
        return Err(EngineError::Invalid(
            "a rule is one sentence of at most 300 characters".to_owned(),
        ));
    }
    let example = item.example.clone().unwrap_or_default();
    let learning = Learning {
        scene: example.scene,
        before: example.before,
        after: example.after,
        reason: rule.to_owned(),
        date: now.get(..10).unwrap_or(now).to_owned(),
        origin: item.source.clone(),
    };
    let root = space.path();
    let rules = read_file(root);
    let proposal = proposal_from(&both(&rules, &read_pending(root)), &learning);
    let next = accept_preference(
        &add_preference(&start(rules.clone()), &proposal),
        &proposal.id,
        None,
    );
    write(store, root, &next, &rules)
}
