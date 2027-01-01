//! The author's preference rules: read, edited and decided through the store, and learned from the
//! corrections the author makes. A correction only ever becomes a proposal.

use vivarium_core::{
    Preference, add_preference, next_id, preferences, remove_preference, replace_preference,
};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit;
use crate::voice::preferences::{
    PreferenceEdit, PreferencesView, both, card, decide_filed, decide_waiting, keep_declined,
    read_file, read_pending, start, write, write_pending,
};

impl Engine {
    /// The author's rules and the proposals that wait.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn preferences(&self) -> Result<PreferencesView, EngineError> {
        let root = self.state().root()?.to_path_buf();
        let mut all = preferences(&read_file(&root));
        all.extend(preferences(&read_pending(&root)));
        let mut kinds: Vec<String> = Vec::new();
        for known in kit::registry()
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
        let mut state = self.state();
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
        let mut state = self.state();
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
        let mut state = self.state();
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
        let mut state = self.state();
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
