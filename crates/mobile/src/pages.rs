//! A root's page and the templates (P6, P26): each call is the engine function the desktop's Tauri command calls, with its
//! payload as JSON (the types in `ui/src/engine/bindings.ts`). A change the file refuses because it moved on is `Stale`: nothing
//! was written, and the screen weighs it by the desktop's own rule.

use vivarium_engine::{PropertyChange, RootEdits, TemplatePlace, TemplatePropertyEdit};

use super::{MobileError, Reviewed, Space, json};
use crate::review::{decoded, reviewed};

#[uniffi::export]
impl Space {
    /// What a root says about itself (`RootProperties`).
    pub fn root_properties(&self, work_id: String, root_id: String) -> Result<String, MobileError> {
        json(&self.engine.root_properties(&work_id, &root_id)?)
    }

    /// The line of a root, its sources and what other files say of it (`RootPageData`).
    pub fn root_page(&self, work_id: String, root_id: String) -> Result<String, MobileError> {
        json(&self.engine.root_page(&work_id, &root_id)?)
    }

    /// The properties the roots of a work use (`UsedProperty[]`).
    pub fn used_properties(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.used_properties(&work_id)?)
    }

    /// What a moment being written is understood to be (`Understanding | null`), for the field of the kit that keeps it.
    pub fn understand_date(
        &self,
        work_id: String,
        key: String,
        text: String,
    ) -> Result<String, MobileError> {
        json(&self.engine.understand_date(&work_id, &key, &text)?)
    }

    /// What a moment of any work is understood to be (`Understanding | null`), for a property that holds one (E162).
    pub fn understand_moment(&self, work_id: String, text: String) -> Result<String, MobileError> {
        json(&self.engine.understand_moment(&work_id, &text)?)
    }

    /// What the roots of a work say of the months, all at once (`RootMoments`).
    pub fn root_moments(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.root_moments(&work_id)?)
    }

    /// Makes one change (`PropertyChange`) to a root's properties or connections (`RootProperties`).
    pub fn change_root_property(
        &self,
        work_id: String,
        root_id: String,
        base: String,
        change_json: String,
    ) -> Result<Reviewed, MobileError> {
        let change: PropertyChange = decoded(&change_json)?;
        Ok(reviewed(
            self.engine
                .change_root_property(&work_id, &root_id, &base, &change),
        ))
    }

    /// Writes the line of a root; the payload is its new revision.
    pub fn describe_root(
        &self,
        work_id: String,
        root_id: String,
        base: String,
        words: String,
    ) -> Reviewed {
        reviewed(self.engine.describe_root(&work_id, &root_id, &base, &words))
    }

    /// Writes the free text of a root (`RootView`), by the desktop's own save; `blocks_json` is its `BlockEdit[]`, numbered
    /// as the file at `base` numbers them.
    pub fn save_root_text(
        &self,
        work_id: String,
        root_id: String,
        base: String,
        blocks_json: String,
    ) -> Result<Reviewed, MobileError> {
        let changes = RootEdits {
            blocks: Some(decoded(&blocks_json)?),
            ..RootEdits::default()
        };
        Ok(reviewed(
            self.engine
                .open_root(&work_id, &root_id)
                .and_then(|_| self.engine.save_root(&work_id, &root_id, &base, changes)),
        ))
    }

    /// «Nuevo grupo»: a named folder within a type.
    pub fn create_root_group(
        &self,
        work_id: String,
        type_id: String,
        name: String,
    ) -> Result<(), MobileError> {
        Ok(self.engine.create_root_group(&work_id, &type_id, &name)?)
    }

    /// Gives a root another name (`RootView`).
    pub fn rename_root(
        &self,
        work_id: String,
        root_id: String,
        base: String,
        name: String,
    ) -> Reviewed {
        reviewed(self.engine.rename_root(&work_id, &root_id, &base, &name))
    }

    /// Takes a property out of a root (`RemovedProperty`).
    pub fn remove_root_property(
        &self,
        work_id: String,
        root_id: String,
        base: String,
        name: String,
    ) -> Reviewed {
        reviewed(
            self.engine
                .remove_root_property(&work_id, &root_id, &base, &name),
        )
    }

    /// Takes a removal back.
    pub fn undo_root_removal(&self, work_id: String, undo: String) -> Reviewed {
        reviewed(self.engine.undo_root_removal(&work_id, &undo))
    }

    /// «Crear su raíz»: the connection becomes a relationship (`NewRelation`).
    pub fn create_connection_root(
        &self,
        work_id: String,
        root_id: String,
        base: String,
        other: String,
    ) -> Reviewed {
        reviewed(
            self.engine
                .create_connection_root(&work_id, &root_id, &base, &other),
        )
    }

    /// The templates of a work (`TemplateView[]`).
    pub fn templates(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.templates(&work_id)?)
    }

    /// What the work's species decides (`SpeciesView`).
    pub fn species(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.species(&work_id)?)
    }

    /// Makes or duplicates a template; the payload is its id.
    pub fn create_template(
        &self,
        work_id: String,
        title: String,
        group: Option<String>,
        from: Option<String>,
    ) -> Reviewed {
        reviewed(self.engine.create_template_in(
            &work_id,
            &title,
            group.as_deref(),
            from.as_deref(),
        ))
    }

    /// Renames a template.
    pub fn rename_template(
        &self,
        work_id: String,
        id: String,
        title: String,
        group: Option<String>,
    ) -> Reviewed {
        reviewed(
            self.engine
                .rename_template_in(&work_id, &id, &title, group.as_deref()),
        )
    }

    /// Reorders a template's properties (`TemplatePlace[]`).
    pub fn arrange_template(
        &self,
        work_id: String,
        id: String,
        places_json: String,
    ) -> Result<Reviewed, MobileError> {
        let places: Vec<TemplatePlace> = decoded(&places_json)?;
        Ok(reviewed(
            self.engine.arrange_template(&work_id, &id, &places),
        ))
    }

    /// Adds a property to a template (`TemplatePropertyEdit`).
    pub fn add_template_property(
        &self,
        work_id: String,
        id: String,
        edit_json: String,
    ) -> Result<Reviewed, MobileError> {
        let edit: TemplatePropertyEdit = decoded(&edit_json)?;
        Ok(reviewed(
            self.engine.add_template_property(&work_id, &id, &edit),
        ))
    }

    /// Changes a property of a template; the payload is how many roots a new name reached.
    pub fn change_template_property(
        &self,
        work_id: String,
        id: String,
        name: String,
        edit_json: String,
    ) -> Result<Reviewed, MobileError> {
        let edit: TemplatePropertyEdit = decoded(&edit_json)?;
        Ok(reviewed(
            self.engine
                .change_template_property(&work_id, &id, &name, &edit),
        ))
    }

    /// Takes a property out of a template.
    pub fn remove_template_property(&self, work_id: String, id: String, name: String) -> Reviewed {
        reviewed(self.engine.remove_template_property(&work_id, &id, &name))
    }

    /// What changing what a property holds would link (`HoldsPreview`).
    pub fn preview_template_holds(
        &self,
        work_id: String,
        id: String,
        name: String,
        holds: String,
    ) -> Result<String, MobileError> {
        json(
            &self
                .engine
                .preview_template_holds(&work_id, &id, &name, &holds)?,
        )
    }

    /// Changes what a property holds.
    pub fn change_template_holds(
        &self,
        work_id: String,
        id: String,
        name: String,
        holds: String,
    ) -> Reviewed {
        reviewed(
            self.engine
                .change_template_holds(&work_id, &id, &name, &holds),
        )
    }

    /// Deletes a template; the payload is how many roots became blank.
    pub fn delete_template(&self, work_id: String, id: String) -> Reviewed {
        reviewed(self.engine.delete_template(&work_id, &id))
    }

    /// What another template would give a root (`TemplateSwitch`).
    pub fn preview_root_template(
        &self,
        work_id: String,
        root_id: String,
        id: String,
    ) -> Result<String, MobileError> {
        json(&self.engine.preview_root_template(&work_id, &root_id, &id)?)
    }

    /// Gives a root another template.
    pub fn change_root_template(&self, work_id: String, root_id: String, id: String) -> Reviewed {
        reviewed(self.engine.change_root_template(&work_id, &root_id, &id))
    }

    /// Puts a template back as the species has it.
    pub fn reset_template(&self, work_id: String, id: String) -> Reviewed {
        reviewed(self.engine.reset_template(&work_id, &id))
    }

    /// Copies a template to another work.
    pub fn copy_template(&self, work_id: String, id: String, to_work_id: String) -> Reviewed {
        reviewed(self.engine.copy_template(&work_id, &id, &to_work_id))
    }

    /// Takes back the last change to templates or to a root's template.
    pub fn undo_template_change(&self, work_id: String) -> Reviewed {
        reviewed(self.engine.undo_template_change(&work_id))
    }
}
