//! Making a proposed change to a template or to a setting of the tree, with the calls the settings
//! screens make.

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit::species::{SpeciesEdit, SpeciesLevel};
use crate::kit::templates::{TemplatePlace, TemplatePropertyEdit};
use crate::team::proposals::{TemplateChange, TreeSetting};

fn unnamed() -> EngineError {
    EngineError::Invalid("no template".to_owned())
}

impl Engine {
    pub(crate) fn make_template_change(
        &self,
        work_id: &str,
        template: Option<&str>,
        change: &TemplateChange,
    ) -> Result<(), EngineError> {
        if let TemplateChange::New { title, group, from } = change {
            let group = group.as_deref();
            return self
                .create_template_in(work_id, title, group, from.as_deref())
                .map(drop);
        }
        let id = template.ok_or_else(unnamed)?;
        match change {
            TemplateChange::New { .. } => Ok(()),
            TemplateChange::Rename { title, group } => {
                self.rename_template_in(work_id, id, title, group.as_deref())
            }
            TemplateChange::Arrange { places } => {
                let places: Vec<TemplatePlace> = places
                    .iter()
                    .map(|one| TemplatePlace {
                        name: one.name.clone(),
                        shown_at_creation: one.shown,
                    })
                    .collect();
                self.arrange_template(work_id, id, &places)
            }
            TemplateChange::Reset => self.reset_template(work_id, id),
            _ => self.make_property_of_template(work_id, id, change),
        }
    }

    fn make_property_of_template(
        &self,
        work_id: &str,
        id: &str,
        change: &TemplateChange,
    ) -> Result<(), EngineError> {
        match change {
            TemplateChange::AddProperty {
                name,
                holds,
                help,
                options,
            } => {
                let edit = TemplatePropertyEdit {
                    name: Some(name.clone()),
                    holds: Some(holds.clone()),
                    help: help.clone(),
                    options: options.clone(),
                    ..TemplatePropertyEdit::default()
                };
                self.add_template_property(work_id, id, &edit)
            }
            TemplateChange::ChangeProperty {
                name,
                to,
                help,
                options,
            } => {
                let edit = TemplatePropertyEdit {
                    name: to.clone(),
                    help: help.clone(),
                    options: options.clone(),
                    ..TemplatePropertyEdit::default()
                };
                self.change_template_property(work_id, id, name, &edit)
                    .map(drop)
            }
            TemplateChange::Holds { name, holds } => self
                .change_template_holds(work_id, id, name, holds)
                .map(drop),
            TemplateChange::RemoveProperty { name } => {
                self.remove_template_property(work_id, id, name)
            }
            _ => Err(unnamed()),
        }
    }

    pub(crate) fn make_tree_setting(
        &self,
        work_id: &str,
        setting: &TreeSetting,
    ) -> Result<(), EngineError> {
        match setting {
            TreeSetting::AddLevel {
                singular,
                plural,
                gender,
                numbered,
            } => {
                let level = SpeciesLevel {
                    id: String::new(),
                    singular: singular.clone(),
                    plural: plural.clone(),
                    gender: gender.clone(),
                    numbered: *numbered,
                };
                self.add_level(work_id, &level).map(drop)
            }
            TreeSetting::Level { .. } => {
                let edit = SpeciesEdit {
                    levels: Some(self.levels_with(work_id, setting)?),
                    ..SpeciesEdit::default()
                };
                self.set_species(work_id, &edit).map(drop)
            }
            TreeSetting::Set {
                numbers,
                outline_name,
                material_name,
                released,
                goes_out,
                dash,
            } => {
                let edit = SpeciesEdit {
                    numbers: numbers.clone(),
                    outline_name: outline_name.clone(),
                    material_name: material_name.clone(),
                    released: released.clone(),
                    goes_out: goes_out.clone(),
                    dash: dash.clone(),
                    ..SpeciesEdit::default()
                };
                self.set_species(work_id, &edit).map(drop)
            }
        }
    }

    /// The tree's levels with one of them said another way.
    fn levels_with(
        &self,
        work_id: &str,
        setting: &TreeSetting,
    ) -> Result<Vec<SpeciesLevel>, EngineError> {
        let mut levels = self.species(work_id)?.levels;
        let TreeSetting::Level {
            id,
            singular,
            plural,
            gender,
            numbered,
        } = setting
        else {
            return Ok(levels);
        };
        for level in levels.iter_mut().filter(|level| level.id == *id) {
            if let Some(singular) = singular {
                level.singular.clone_from(singular);
            }
            if let Some(plural) = plural {
                level.plural.clone_from(plural);
            }
            if let Some(gender) = gender {
                level.gender.clone_from(gender);
            }
            level.numbered = numbered.unwrap_or(level.numbered);
        }
        Ok(levels)
    }
}
