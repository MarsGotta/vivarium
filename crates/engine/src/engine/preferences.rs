//! The author's preference rules: read, edited and decided through the store, and learned from the
//! corrections the author makes. A correction only ever becomes a proposal.

use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{
    Learning, Preference, accept_preference, add_preference, new_preferences_file, next_id,
    preferences, proposal_from, remove_preference, replace_preference,
};

use super::{Engine, lock};
use crate::agent::{self, AgentLayer, Layers, TrayKind};
use crate::error::EngineError;
use crate::store::{Directory, Store};
use crate::voice;

/// Where the rules live, relative to the author space.
pub(crate) const FILE: &str = "voice/preferences.md";

/// Where the proposals that wait for the author live, outside their files: only an accepted rule is
/// written to the voice folder.
const PENDING: &str = ".vivarium/preferences-proposals.md";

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

fn words(rule: &str) -> String {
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
    let tray = agent::tray_waiting(&layers, AgentLayer::Space).into_iter();
    let tray = tray.filter(|item| item.kind == TrayKind::Preference);
    known.waiting.extend(tray.map(|item| item.text));
    known.declined = declined(space);
    known
}

fn declined(space: &Directory) -> Vec<String> {
    agent::outcomes(space)
        .iter()
        .filter(|line| line["kind"] == "preference" && line["outcome"] == "rejected")
        .filter_map(|line| line["proposed"].as_str().map(str::to_owned))
        .collect()
}

/// Decides the proposal that waits in «Preferencias» and gives its rule, if it is one of those.
fn decide_waiting(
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
fn decide_filed(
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
fn keep_declined(store: &mut Store, root: &Path, rule: &str, now: &str) -> Result<(), EngineError> {
    let id = crate::random::uuid()?;
    let verdict = agent::Verdict {
        kind: "preference",
        label: "preference",
        outcome: agent::Decided::Rejected,
        id: &id,
        part: None,
        quote: "",
        proposed: rule,
    };
    agent::decided(store, &Directory::open(root)?, now, &verdict);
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

fn card(all: &[Preference], preference: &Preference) -> PreferenceCard {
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

pub(crate) fn read_file(space: &Path) -> String {
    std::fs::read_to_string(space.join(FILE)).unwrap_or_default()
}

fn read_pending(space: &Path) -> String {
    std::fs::read_to_string(space.join(PENDING)).unwrap_or_default()
}

fn write_pending(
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
fn both(rules: &str, pending: &str) -> String {
    format!("{rules}\n\n{pending}")
}

fn write(store: &mut Store, root: &Path, next: &str, source: &str) -> Result<(), EngineError> {
    if next == source {
        return Ok(());
    }
    let space = Directory::open(root)?;
    voice::ensure_index(store, &space)?;
    voice::put_from(store, &space, Path::new(FILE), next, source)
}

fn start(source: String) -> String {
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

/// The longest rule the review tray writes, in characters.
const RULE_LIMIT: usize = 300;

/// Writes a rule she accepted in the review tray into her preferences, as a proposal she accepts in
/// «Preferencias» is written: on its own, or as one more example of the accepted rule it resembles.
///
/// # Errors
/// When the rule says nothing or is too long, or the file cannot be written.
pub(crate) fn accept_rule(
    store: &mut Store,
    space: &Directory,
    item: &crate::agent::Stored,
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

impl Engine {
    /// The author's rules and the proposals that wait.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn preferences(&self) -> Result<PreferencesView, EngineError> {
        let root = lock(&self.state).root()?.to_path_buf();
        let mut all = preferences(&read_file(&root));
        all.extend(preferences(&read_pending(&root)));
        let mut kinds: Vec<String> = Vec::new();
        for known in crate::kit::registry()
            .iter()
            .flat_map(|data| &data.kit.bring_in.scene_kinds)
        {
            if !kinds
                .iter()
                .any(|kind| vivarium_core::same_scene(kind, known))
            {
                kinds.push(known.clone());
            }
        }
        for scene in all
            .iter()
            .map(|p| p.scene.clone())
            .filter(|s| !s.is_empty())
        {
            if !kinds
                .iter()
                .any(|known| vivarium_core::same_scene(known, &scene))
            {
                kinds.push(scene);
            }
        }
        let cards = |proposed: bool| {
            all.iter()
                .filter(|p| p.proposed == proposed)
                .map(|p| card(&all, p))
                .collect()
        };
        Ok(PreferencesView {
            rules: cards(false),
            proposals: cards(true),
            scene_kinds: kinds,
        })
    }

    /// Adds a rule the author wrote.
    ///
    /// # Errors
    /// When the rule is empty or the file cannot be written.
    pub fn add_preference(&self, edit: &PreferenceEdit) -> Result<PreferencesView, EngineError> {
        let rule = edit.rule.trim();
        if rule.is_empty() {
            return Err(EngineError::Invalid("the rule says nothing".to_owned()));
        }
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let source = start(read_file(&root));
        let preference = Preference {
            id: next_id(&both(&source, &read_pending(&root))),
            rule: rule.to_owned(),
            scene: edit.scene.trim().to_owned(),
            before: edit.before.trim().to_owned(),
            after: edit.after.trim().to_owned(),
            since: self.today(),
            times: 1,
            ..Preference::default()
        };
        write(
            &mut state.store,
            &root,
            &add_preference(&source, &preference),
            &source,
        )?;
        drop(state);
        self.preferences()
    }

    /// Changes a rule's words, scene and first example; its count and other examples stay.
    ///
    /// # Errors
    /// When the rule is not there or the file cannot be written.
    pub fn edit_preference(
        &self,
        id: &str,
        edit: &PreferenceEdit,
    ) -> Result<PreferencesView, EngineError> {
        let rule = edit.rule.trim();
        if rule.is_empty() {
            return Err(EngineError::Invalid("the rule says nothing".to_owned()));
        }
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let source = read_file(&root);
        let mut preference = preferences(&source)
            .into_iter()
            .find(|p| p.id == id)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
        preference.rule = rule.to_owned();
        preference.scene = edit.scene.trim().to_owned();
        preference.before = edit.before.trim().to_owned();
        preference.after = edit.after.trim().to_owned();
        let next = replace_preference(&source, id, &preference);
        write(&mut state.store, &root, &next, &source)?;
        drop(state);
        self.preferences()
    }

    /// Removes a rule or a proposal.
    ///
    /// # Errors
    /// When the rule is not there or the file cannot be written.
    pub fn remove_preference(&self, id: &str) -> Result<PreferencesView, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let waiting = read_pending(&root);
        if let Some(proposal) = preferences(&waiting).into_iter().find(|p| p.id == id) {
            keep_declined(&mut state.store, &root, &proposal.rule, &(self.now)())?;
            let next = remove_preference(&waiting, id);
            write_pending(&mut state.store, &root, &next, &waiting)?;
            drop(state);
            return self.preferences();
        }
        let source = read_file(&root);
        if !preferences(&source).iter().any(|p| p.id == id) {
            return Err(EngineError::NotFound(id.to_owned()));
        }
        let next = remove_preference(&source, id);
        write(&mut state.store, &root, &next, &source)?;
        drop(state);
        self.preferences()
    }

    /// Accepts a proposal, with the scene kind the author chose for it, or discards it.
    ///
    /// # Errors
    /// When the proposal is not there or the file cannot be written.
    pub fn decide_preference(
        &self,
        id: &str,
        accept: bool,
        scene: Option<&str>,
    ) -> Result<PreferencesView, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let rule = match decide_waiting(&mut state.store, &root, (id, accept, scene))? {
            Some(rule) => rule,
            None => decide_filed(&mut state.store, &root, (id, accept, scene))?,
        };
        if !accept {
            keep_declined(&mut state.store, &root, &rule, &(self.now)())?;
        }
        drop(state);
        self.preferences()
    }
}
