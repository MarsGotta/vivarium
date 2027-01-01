//! Which tool did a run, and the model it said it used. The choice in Settings says who should do a
//! task; what is signed, written down and shown comes from here, which says who did.

use std::sync::{Arc, Mutex};

use crate::base::assistants::Model;
use crate::base::locks::lock;

/// The longest name of a model kept: what a tool reports is untrusted.
const NAME: usize = 80;

/// Shared by a run and by whatever writes down what it left.
#[derive(Clone)]
pub(crate) struct Ran(Arc<Mutex<Record>>);

struct Record {
    tool: Model,
    model: Option<String>,
}

impl Ran {
    /// The record of a run that has asked nobody yet: the tool chosen for it.
    pub(crate) fn chosen(tool: Model) -> Self {
        Self(Arc::new(Mutex::new(Record { tool, model: None })))
    }

    /// `tool` does the run, from now on: a model reported before belongs to another try.
    pub(crate) fn by(&self, tool: Model) {
        *lock(&self.0) = Record { tool, model: None };
    }

    /// Takes the model the tool says it used, when it reads as a model's name.
    pub(crate) fn reported(&self, model: Option<&str>) {
        let named = model.filter(|name| {
            !name.is_empty()
                && name.len() <= NAME
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-._:/[]".contains(c))
        });
        if let Some(name) = named {
            lock(&self.0).model = Some(name.to_owned());
        }
    }

    pub(crate) fn tool(&self) -> Model {
        lock(&self.0).tool
    }

    pub(crate) fn model(&self) -> Option<String> {
        lock(&self.0).model.clone()
    }

    /// The tool as a saved talk and a proposal of a close name it.
    pub(crate) fn signature(&self) -> &'static str {
        match self.tool() {
            Model::Claude => vivarium_core::CLAUDE,
            Model::Codex => vivarium_core::CODEX,
        }
    }

    /// The tool as the front matter of a file and the review tray name it.
    pub(crate) fn author(&self) -> &'static str {
        match self.tool() {
            Model::Claude => "ai:claude",
            Model::Codex => "ai:codex",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_models_name_is_kept_and_another_try_forgets_it() {
        let ran = Ran::chosen(Model::Claude);
        ran.reported(Some("claude-test-1[1m]"));
        ran.reported(Some("two\nlines"));
        ran.reported(None);
        assert_eq!(ran.model().as_deref(), Some("claude-test-1[1m]"));
        ran.by(Model::Codex);
        assert_eq!((ran.tool(), ran.model()), (Model::Codex, None));
        assert_eq!((ran.signature(), ran.author()), ("Codex", "ai:codex"));
    }
}
