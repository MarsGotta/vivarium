//! Looking at a change to a template or to a setting of the tree. Nothing is written.

use std::fmt;

use vivarium_core::{Template, TemplateProperty};

use crate::kit::species::{SpeciesLevel, SpeciesView};
use crate::kit::templates;
use crate::roots::templates::rewritten_roots;
use crate::store::hash;
use crate::team::proposals::changes::look::{Looked, Looker, Refusal, refusal};
use crate::team::proposals::changes::{ChangeBlock, TemplateChange, TreeSetting};
use crate::tree::types;

fn refused(why: impl Into<String>) -> Refusal {
    refusal(ChangeBlock::Refused, why)
}

fn already() -> Refusal {
    refusal(ChangeBlock::AlreadySo, "it already is that way")
}

/// What was said where something else would be, when something was.
fn replaced(pairs: &[(&Option<String>, &str)]) -> Result<Option<String>, Refusal> {
    let changed: Vec<&str> = pairs
        .iter()
        .filter(|(new, now)| new.as_ref().is_some_and(|new| new.trim() != *now))
        .map(|(_, now)| *now)
        .collect();
    if changed.is_empty() {
        return Err(already());
    }
    let said: Vec<&str> = changed.into_iter().filter(|now| !now.is_empty()).collect();
    Ok((!said.is_empty()).then(|| said.join(" · ")))
}

impl Looker<'_> {
    pub(super) fn template_change(
        &self,
        template: Option<&str>,
        change: &TemplateChange,
    ) -> Result<Looked, Refusal> {
        let mut looked = Looked::default();
        let Some(id) = template else {
            return self.new_template(change);
        };
        let (held, source) = self.held_template(id)?;
        looked
            .names
            .insert("template".to_owned(), held.title.clone());
        looked.before = of_template(&held, change)?;
        let roots = self.roots_it_rewrites(id, change);
        if !roots.is_empty() {
            looked
                .names
                .insert("roots".to_owned(), roots.len().to_string());
            looked.names.insert("group".to_owned(), held.group.clone());
        }
        // Which roots it rewrites is part of what she accepts: another set is another change.
        looked.seen = hash(format!("{source}\n{}", roots.join("\n")).as_bytes());
        Ok(looked)
    }

    /// The roots the change writes besides the template. She is told how many; a model never is.
    fn roots_it_rewrites(&self, id: &str, change: &TemplateChange) -> Vec<String> {
        let (name, new) = match change {
            TemplateChange::ChangeProperty {
                name, to: Some(to), ..
            } if to.trim() != name => (name, Some(to.trim())),
            TemplateChange::Holds { name, .. } => (name, None),
            _ => return Vec::new(),
        };
        rewritten_roots(self.work, id, name, new)
    }

    fn new_template(&self, change: &TemplateChange) -> Result<Looked, Refusal> {
        let TemplateChange::New { title, from, .. } = change else {
            return Err(refused("name the template"));
        };
        let mut looked = Looked::default();
        if title.trim().is_empty() {
            return Err(refused("a template needs a name"));
        }
        if let Some(from) = from {
            let title = self.held_template(from)?.0.title;
            looked.names.insert("from".to_owned(), title);
        }
        Ok(looked)
    }

    /// The template `id` as the work has it, and its file's text when it has one of its own.
    fn held_template(&self, id: &str) -> Result<(Template, String), Refusal> {
        let gone = || refusal(ChangeBlock::Gone, format!("there is no template {id}"));
        let own = templates::files(self.work);
        if let Some(files) = own {
            let found = files.into_iter().find(|(_, _, one)| one.id == id);
            return found.map(|(_, source, one)| (one, source)).ok_or_else(gone);
        }
        let shipped = templates::of_types(self.types, true)
            .into_iter()
            .find(|one| one.id == id)
            .ok_or_else(gone)?;
        Ok((shipped, String::new()))
    }

    pub(super) fn tree_setting(&self, setting: &TreeSetting) -> Result<Looked, Refusal> {
        // What the window of the settings shows: the levels of a work with no file come from its kit.
        let species = types::species_of(self.work.path(), self.work, self.kit);
        let mut looked = Looked::default();
        looked.before = match setting {
            TreeSetting::Set { .. } => of_species(&species, setting)?,
            TreeSetting::Level { id, .. } => {
                let level = species
                    .levels
                    .iter()
                    .find(|level| level.id == *id)
                    .ok_or_else(|| refusal(ChangeBlock::Gone, format!("there is no level {id}")))?;
                looked
                    .names
                    .insert("level".to_owned(), level.singular.clone());
                of_level(level, setting)?
            }
            TreeSetting::AddLevel { singular, .. } if singular.trim().is_empty() => {
                return Err(refused("a level needs a name"));
            }
            TreeSetting::AddLevel { .. } => None,
        };
        looked.seen = seen_of(&species);
        Ok(looked)
    }
}

/// What a card about the tree keeps of what it saw.
fn seen_of(species: &SpeciesView) -> String {
    hash(format!("{:?}", AsFirstShipped(species)).as_bytes())
}

/// The view printed with the fields 0.4.0 had, so that a card made by it is still about the same tree.
struct AsFirstShipped<'a>(&'a SpeciesView);

impl fmt::Debug for AsFirstShipped<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let view = self.0;
        out.debug_struct("SpeciesView")
            .field("id", &view.id)
            .field("title", &view.title)
            .field("levels", &view.levels)
            .field("numbers", &view.numbers)
            .field("outline_name", &view.outline_name)
            .field("material_name", &view.material_name)
            .field("released", &view.released)
            .field("firm_at", &view.firm_at)
            .field("goes_out", &view.goes_out)
            .field("dash", &view.dash)
            .field("zeed", &view.zeed)
            .field("tone", &view.tone)
            .field("readings", &view.readings)
            .field("own", &view.own)
            .finish()
    }
}

fn property<'a>(held: &'a Template, name: &str) -> Result<&'a TemplateProperty, Refusal> {
    let found = held.properties.iter().find(|one| one.name == name);
    found.ok_or_else(|| refusal(ChangeBlock::Gone, format!("it has no property {name}")))
}

fn of_template(held: &Template, change: &TemplateChange) -> Result<Option<String>, Refusal> {
    Ok(match change {
        TemplateChange::New { .. } => return Err(refused("a new template has no id yet")),
        TemplateChange::Rename { title, group } => {
            replaced(&[(&Some(title.clone()), &held.title), (group, &held.group)])?
        }
        TemplateChange::Arrange { places } => {
            for place in places {
                property(held, &place.name)?;
            }
            Some(names_of(held))
        }
        // Her own changes to it go: what it has now is what the card says it replaces.
        TemplateChange::Reset => Some(names_of(held)),
        _ => of_one_property(held, change)?,
    })
}

/// A property added or taken out, which replaces no words.
fn of_one_property(held: &Template, change: &TemplateChange) -> Result<Option<String>, Refusal> {
    match change {
        TemplateChange::AddProperty { name, .. } if property(held, name).is_ok() => Err(already()),
        TemplateChange::AddProperty { .. } => Ok(None),
        TemplateChange::RemoveProperty { name } => property(held, name).map(|_| None),
        _ => of_rewritten(held, change),
    }
}

fn of_rewritten(held: &Template, change: &TemplateChange) -> Result<Option<String>, Refusal> {
    match change {
        TemplateChange::ChangeProperty {
            name,
            to,
            help,
            options,
        } => of_property(property(held, name)?, [to, help], options.as_deref()),
        TemplateChange::Holds { name, holds } => {
            let now = property(held, name)?.holds.word().to_owned();
            replaced(&[(&Some(holds.clone()), &now)])
        }
        _ => Err(refused("that is no change of a property")),
    }
}

fn names_of(held: &Template) -> String {
    let names = held.properties.iter().map(|one| one.name.as_str());
    names.collect::<Vec<_>>().join(", ")
}

fn of_property(
    now: &TemplateProperty,
    [to, help]: [&Option<String>; 2],
    options: Option<&[String]>,
) -> Result<Option<String>, Refusal> {
    let options = options.map(|one| one.join(", "));
    replaced(&[
        (to, &now.name),
        (help, &now.help),
        (&options, &now.options.join(", ")),
    ])
}

fn of_species(species: &SpeciesView, setting: &TreeSetting) -> Result<Option<String>, Refusal> {
    let TreeSetting::Set {
        numbers,
        outline_name,
        material_name,
        released,
        goes_out,
        dash,
    } = setting
    else {
        return Err(refused("that is no setting of the tree"));
    };
    let listed = [
        (numbers, &["3.2", "none"][..]),
        (released, &["together", "installments"][..]),
        (goes_out, &["all", "text"][..]),
        (dash, &["list", "dialogue"][..]),
    ];
    for (asked, known) in listed {
        if let Some(asked) = asked
            && !known.contains(&asked.as_str())
        {
            return Err(refused(format!("it is one of: {}", known.join(", "))));
        }
    }
    replaced(&[
        (numbers, &species.numbers),
        (outline_name, &species.outline_name),
        (material_name, &species.material_name),
        (released, &species.released),
        (goes_out, &species.goes_out),
        (dash, &species.dash),
    ])
}

fn of_level(level: &SpeciesLevel, setting: &TreeSetting) -> Result<Option<String>, Refusal> {
    let TreeSetting::Level {
        singular,
        plural,
        gender,
        numbered,
        ..
    } = setting
    else {
        return Err(refused("that is no change of a level"));
    };
    let numbered_now = level.numbered.to_string();
    let numbered = numbered.map(|one| one.to_string());
    let gender_now = level.gender.clone();
    replaced(&[
        (singular, &level.singular),
        (plural, &level.plural),
        (gender, &gender_now),
        (&numbered, &numbered_now),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card that waits when she updates, or that comes from her other computer, was made by the first version.
    #[test]
    fn a_card_about_the_tree_saw_what_the_first_version_saw() {
        let word = str::to_owned;
        let view = SpeciesView {
            id: word("long-form-narrative"),
            title: word("Novel \"one\""),
            levels: vec![SpeciesLevel {
                id: word("part"),
                singular: word("Part"),
                plural: word("Parts"),
                gender: word("feminine"),
                numbered: true,
            }],
            numbers: word("3.2"),
            outline_name: word("Order"),
            material_name: word("Material"),
            released: word("installments"),
            firm_at: word("publish"),
            goes_out: word("text"),
            dash: word("dialogue"),
            zeed: vec![word("Who wants what?")],
            tone: vec![word("warmth")],
            readings: Vec::new(),
            own: true,
            narrative: true,
            short_texts: false,
            choices: Vec::new(),
        };

        // The number 0.4.0 gives for these values, taken with its own definitions of the two views.
        assert_eq!(
            seen_of(&view),
            "93344f9a4b1c7a4371441de2c4d6b77e362639a696171e10ef462ebddc786337"
        );
    }
}
