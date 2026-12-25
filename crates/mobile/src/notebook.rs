//! What the Cuaderno tab and the pages that hang from Tú read through the bridge: the work's notebook, its calendar, «Dónde
//! estamos», the metrics, the project's health and the author's voice. Every read returns the desktop's own payload as JSON (the type
//! in `ui/src/engine/bindings.ts`), computed by the same engine function the desktop's Tauri command calls. The few writes are the
//! ones the desktop makes, through the engine's store: a new decision, the voice by hand and the fixes of Salud.

use vivarium_engine::VoicePart;

use crate::docs::parsed;

use super::clock::offset_at;
use super::{MobileError, Space, json};

#[uniffi::export]
impl Space {
    /// The work's notebook as the desktop's `notebook` command returns it (`Notebook`), as JSON.
    pub fn notebook(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.notebook(&work_id)?)
    }

    /// Every text of the work that still tells a version a decision replaced (`RetiredPlace[]`), as JSON: what says where a
    /// decision stands.
    pub fn retired_everywhere(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.retired_everywhere(&work_id)?)
    }

    /// Starts a decision of the notebook, a file under `notebook/` with the day it is made on (`NotebookEntry`), as JSON.
    pub fn create_decision(&self, work_id: String, title: String) -> Result<String, MobileError> {
        json(
            &self
                .engine
                .create_notebook_entry(&work_id, "decision", &title, None)?,
        )
    }

    /// Creates a root of a type of the work's kit with the desktop's own function: a draft from the kit's template, written through
    /// the store (`RootView`), as JSON. `date` is today as `YYYY-MM-DD`.
    pub fn create_root(
        &self,
        work_id: String,
        type_id: String,
        name: String,
        date: String,
    ) -> Result<String, MobileError> {
        json(
            &self
                .engine
                .create_root(&work_id, &type_id, &name, &date, None)?,
        )
    }

    /// The parts of the work with their days, as the desktop's `work_calendar` returns them (`Calendar`), as JSON.
    pub fn work_calendar(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.work_calendar(&work_id)?)
    }

    /// «Dónde estamos» as the desktop's `where_we_are_view` returns it (`WhereWeAreView`), as JSON, on the author's clock: `now` in
    /// seconds since 1970 and `zone` her offset from UTC then, in seconds east; a moment of the other half of the year has its own.
    /// Nothing is written and no model is asked.
    pub fn where_we_are_view(
        &self,
        work_id: String,
        now: u32,
        zone: i32,
    ) -> Result<String, MobileError> {
        let pinned = zone - offset_at(i64::from(now));
        json(
            &self
                .engine
                .where_we_are_view(&work_id, now, &|seconds| offset_at(seconds) + pinned)?,
        )
    }

    /// How many words the saved text of a part holds, without opening it for writing: what tells a part that is written from one that is still to be written.
    pub fn part_words(&self, work_id: String, part_id: String) -> Result<u32, MobileError> {
        Ok(self.engine.saved_words(&work_id, &part_id)?)
    }

    /// The work's mentions and craft as the desktop's `work_metrics` returns them (`WorkMetrics`), as JSON, for the text on disk. The
    /// engine indexes the work it has open, so this opens it first, as the desktop does when the author opens a tree.
    pub fn work_metrics(&self, work_id: String) -> Result<String, MobileError> {
        self.engine.open_work(&work_id)?;
        json(&self.engine.work_metrics(&work_id, None)?)
    }

    /// The work's health as the desktop's `project_health` returns it (`HealthFinding[]`), as JSON, reading the work's index as `work_metrics` does.
    pub fn project_health(&self, work_id: String) -> Result<String, MobileError> {
        self.engine.open_work(&work_id)?;
        json(&self.engine.project_health(&work_id)?)
    }

    /// The author's voice as the desktop's `voice` returns it (`VoiceView`), as JSON.
    pub fn voice(&self) -> Result<String, MobileError> {
        json(&self.engine.voice()?)
    }

    /// Replaces by hand the traits of the current voice (`ideal` false) or what the ideal voice declares (`ideal` true) of one
    /// kind of writing, through the store.
    pub fn edit_voice(&self, ideal: bool, text: String, kind: String) -> Result<(), MobileError> {
        let part = if ideal {
            VoicePart::Ideal
        } else {
            VoicePart::Current
        };
        Ok(self.engine.edit_voice(part, &text, Some(&kind))?)
    }

    /// One change to the voice of a kind of writing (`VoiceAction` as JSON), by the desktop's own `change_voice`; answers with the
    /// voice as it is then (`VoiceView`).
    pub fn change_voice(&self, kind: String, action_json: String) -> Result<String, MobileError> {
        let action = parsed(&action_json)?;
        json(&self.engine.change_voice(&kind, action)?)
    }

    /// The versions of a trait (`VoiceVersion[]`), newest first.
    pub fn voice_history(&self, kind: String, name: String) -> Result<String, MobileError> {
        json(&self.engine.voice_history(&kind, &name)?)
    }

    /// The sentences of her parts that hold what she looks for (`VoiceSentence[]`).
    pub fn voice_sentences(&self, query: String) -> Result<String, MobileError> {
        json(&self.engine.voice_sentences(&query)?)
    }

    /// Remembers that a proposal is not her, so that it is not made again.
    pub fn decline_voice(&self, text: String) -> Result<(), MobileError> {
        Ok(self.engine.decline_voice(&text)?)
    }

    /// Keeps an alias in one root and takes it out of the others that declare it (the fix of «Elegir de quién es»).
    pub fn resolve_alias(
        &self,
        work_id: String,
        alias: String,
        keep: String,
    ) -> Result<(), MobileError> {
        Ok(self.engine.resolve_alias(&work_id, &alias, &keep)?)
    }

    /// Takes an alias that is part of other roots' names out of every root that declares it.
    pub fn drop_alias(&self, work_id: String, alias: String) -> Result<(), MobileError> {
        Ok(self.engine.drop_alias(&work_id, &alias)?)
    }

    /// Keeps an alias where it is though it is part of other roots' names.
    pub fn keep_alias(&self, work_id: String, alias: String) -> Result<(), MobileError> {
        Ok(self.engine.keep_alias(&work_id, &alias)?)
    }

    /// Reads the work's index again.
    pub fn rebuild_index(&self, work_id: String) -> Result<(), MobileError> {
        Ok(self.engine.rebuild_index(&work_id)?)
    }
}
