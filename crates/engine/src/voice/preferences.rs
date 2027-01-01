//! The files of the author's preference rules, and of the ones that wait for her.

use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{
    Learning, Preference, accept_preference, add_preference, new_preferences_file, preferences,
    proposal_from, remove_preference,
};

use crate::base::error::EngineError;
use crate::base::{random, reads};
use crate::store::outcomes::{self, Decided, Verdict};
use crate::store::{Directory, Store};
use crate::voice;

/// Where the rules live, relative to the author space.
pub(crate) const FILE: &str = "voice/preferences.md";

/// Where the proposals that wait for the author live, outside their files: only an accepted rule is
/// written to the voice folder.
pub(crate) const PENDING: &str = ".vivarium/preferences-proposals.md";

pub(crate) fn read_file(space: &Path) -> String {
    reads::read_to_string(space.join(FILE)).unwrap_or_default()
}

pub(crate) fn read_pending(space: &Path) -> String {
    reads::read_to_string(space.join(PENDING)).unwrap_or_default()
}

pub(crate) fn write_pending(
    store: &mut Store,
    root: &Path,
    next: &str,
    source: &str,
) -> Result<(), EngineError> {
    if next == source {
        return Ok(());
    }
    let space = Directory::open(root)?;
    voice::put_from(store, &space, Path::new(PENDING), next, source)
}

/// The rules and the waiting proposals as one list, for ids that never repeat across both files.
pub(crate) fn both(rules: &str, pending: &str) -> String {
    format!("{rules}\n\n{pending}")
}

pub(crate) fn write(
    store: &mut Store,
    root: &Path,
    next: &str,
    source: &str,
) -> Result<(), EngineError> {
    if next == source {
        return Ok(());
    }
    let space = Directory::open(root)?;
    voice::ensure_index(store, &space)?;
    voice::put_from(store, &space, Path::new(FILE), next, source)
}

pub(crate) fn start(source: String) -> String {
    if source.is_empty() {
        new_preferences_file()
    } else {
        source
    }
}

/// Writes down the proposal a correction makes, unless the same correction is already there. The
/// proposal waits outside the author's files until they accept it.
pub(crate) fn learn(
    store: &mut Store,
    root: &Path,
    learning: &Learning,
) -> Result<(), EngineError> {
    let rules = read_file(root);
    let waiting = read_pending(root);
    let all = both(&rules, &waiting);
    let again = preferences(&all)
        .iter()
        .any(|p| p.before == learning.before && p.after == learning.after);
    if again {
        return Ok(());
    }
    let source = if waiting.is_empty() {
        new_preferences_file()
    } else {
        waiting.clone()
    };
    let next = add_preference(&source, &proposal_from(&all, learning));
    write_pending(store, root, &next, &waiting)
}

/// One more before and after of a rule.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ExampleCard {
    /// What the author did not want.
    pub before: String,
    /// What they wanted.
    pub after: String,
}

/// A rule or a proposal as the screen shows it.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PreferenceCard {
    /// The rule's id.
    pub id: String,
    /// The rule in the author's words.
    pub rule: String,
    /// The kind of scene it applies to; empty for every scene.
    pub scene: String,
    /// What the author did not want.
    pub before: String,
    /// What they wanted.
    pub after: String,
    /// More examples.
    pub more: Vec<ExampleCard>,
    /// The day it was written down.
    pub since: String,
    /// How many corrections stand behind it.
    pub times: u32,
    /// Where it comes from.
    pub origin: String,
    /// The rule a proposal would strengthen.
    pub strengthens: Option<String>,
    /// That rule's words.
    pub strengthens_rule: Option<String>,
}

/// Decides the proposal that waits in «Preferencias» and gives its rule, if it is one of those.
pub(crate) fn decide_waiting(
    store: &mut Store,
    root: &Path,
    (id, accept, scene): (&str, bool, Option<&str>),
) -> Result<Option<String>, EngineError> {
    let waiting = read_pending(root);
    let Some(proposal) = preferences(&waiting).into_iter().find(|p| p.id == id) else {
        return Ok(None);
    };
    if accept {
        let rules = read_file(root);
        let next = accept_preference(&add_preference(&start(rules.clone()), &proposal), id, scene);
        write(store, root, &next, &rules)?;
    }
    let next = remove_preference(&waiting, id);
    write_pending(store, root, &next, &waiting)?;
    Ok(Some(proposal.rule))
}

/// The same for a proposal written among her rules.
pub(crate) fn decide_filed(
    store: &mut Store,
    root: &Path,
    (id, accept, scene): (&str, bool, Option<&str>),
) -> Result<String, EngineError> {
    let source = read_file(root);
    let proposal = preferences(&source)
        .into_iter()
        .find(|p| p.id == id && p.proposed)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    let next = if accept {
        accept_preference(&source, id, scene)
    } else {
        remove_preference(&source, id)
    };
    write(store, root, &next, &source)?;
    Ok(proposal.rule)
}

/// Keeps that she turned `rule` down, so that no run proposes it again. A record is a courtesy.
pub(crate) fn keep_declined(
    store: &mut Store,
    root: &Path,
    rule: &str,
    now: &str,
) -> Result<(), EngineError> {
    let id = random::uuid()?;
    let verdict = Verdict {
        kind: "preference",
        label: "preference",
        outcome: Decided::Rejected,
        id: &id,
        part: None,
        quote: "",
        proposed: rule,
    };
    outcomes::decided(store, &Directory::open(root)?, now, &verdict);
    Ok(())
}

/// The rules by kind of scene, the proposals that wait, and the kinds the kit names.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PreferencesView {
    /// The accepted rules, in the file's order.
    pub rules: Vec<PreferenceCard>,
    /// The proposals that wait for the author.
    pub proposals: Vec<PreferenceCard>,
    /// The kinds of scene to choose from: the kit's, then any the author wrote.
    pub scene_kinds: Vec<String>,
}

/// What the author writes when they add or edit a rule.
#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PreferenceEdit {
    /// The rule.
    pub rule: String,
    /// The kind of scene; empty for every scene.
    pub scene: String,
    /// What they did not want.
    pub before: String,
    /// What they wanted.
    pub after: String,
}

pub(crate) fn card(all: &[Preference], preference: &Preference) -> PreferenceCard {
    PreferenceCard {
        id: preference.id.clone(),
        rule: preference.rule.clone(),
        scene: preference.scene.clone(),
        before: preference.before.clone(),
        after: preference.after.clone(),
        more: preference
            .more
            .iter()
            .map(|(before, after)| ExampleCard {
                before: before.clone(),
                after: after.clone(),
            })
            .collect(),
        since: preference.since.clone(),
        times: u32::try_from(preference.times).unwrap_or(u32::MAX),
        origin: preference.origin.clone(),
        strengthens_rule: preference
            .strengthens
            .as_ref()
            .and_then(|id| all.iter().find(|other| other.id == *id))
            .map(|other| other.rule.clone()),
        strengthens: preference.strengthens.clone(),
    }
}
