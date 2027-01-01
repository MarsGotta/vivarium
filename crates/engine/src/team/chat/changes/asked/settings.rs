//! Changes to templates and to the settings of the tree, as a model says them.

use serde::Deserialize;

use crate::team::chat::changes::asked::needed;
use crate::team::proposals::{ProposedChange, ShownProperty, TemplateChange, TreeSetting};

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum TemplateDoing {
    New,
    Rename,
    Arrange,
    AddProperty,
    ChangeProperty,
    Holds,
    RemoveProperty,
    Reset,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TemplateAsked {
    action: TemplateDoing,
    template: Option<String>,
    title: Option<String>,
    group: Option<String>,
    from: Option<String>,
    places: Option<Vec<ShownProperty>>,
    name: Option<String>,
    holds: Option<String>,
    help: Option<String>,
    options: Option<Vec<String>>,
    to: Option<String>,
}

pub(crate) fn template(one: TemplateAsked) -> Result<ProposedChange, String> {
    let template = match one.action {
        TemplateDoing::New => None,
        _ => Some(needed(one.template.clone(), "template")?),
    };
    let change = match one.action {
        TemplateDoing::New => TemplateChange::New {
            title: needed(one.title, "title")?,
            group: one.group,
            from: one.from,
        },
        _ => kept(one)?,
    };
    Ok(ProposedChange::Template {
        template,
        change: Box::new(change),
    })
}

/// A change to a template that is already there.
fn kept(one: TemplateAsked) -> Result<TemplateChange, String> {
    Ok(match one.action {
        TemplateDoing::Rename => TemplateChange::Rename {
            title: needed(one.title, "title")?,
            group: one.group,
        },
        TemplateDoing::Arrange => TemplateChange::Arrange {
            places: needed(one.places, "places")?,
        },
        TemplateDoing::Reset => TemplateChange::Reset,
        _ => property(one)?,
    })
}

fn property(one: TemplateAsked) -> Result<TemplateChange, String> {
    let name = needed(one.name, "name")?;
    Ok(match one.action {
        TemplateDoing::AddProperty => TemplateChange::AddProperty {
            name,
            holds: needed(one.holds, "holds")?,
            help: one.help,
            options: one.options,
        },
        TemplateDoing::ChangeProperty => TemplateChange::ChangeProperty {
            name,
            to: one.to,
            help: one.help,
            options: one.options,
        },
        TemplateDoing::Holds => TemplateChange::Holds {
            name,
            holds: needed(one.holds, "holds")?,
        },
        _ => TemplateChange::RemoveProperty { name },
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum TreeDoing {
    Set,
    Level,
    AddLevel,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TreeAsked {
    action: TreeDoing,
    numbers: Option<String>,
    outline_name: Option<String>,
    material_name: Option<String>,
    released: Option<String>,
    goes_out: Option<String>,
    dash: Option<String>,
    level: Option<String>,
    singular: Option<String>,
    plural: Option<String>,
    gender: Option<String>,
    numbered: Option<bool>,
}

pub(crate) fn tree(one: TreeAsked) -> Result<ProposedChange, String> {
    let setting = match one.action {
        TreeDoing::Set => TreeSetting::Set {
            numbers: one.numbers,
            outline_name: one.outline_name,
            material_name: one.material_name,
            released: one.released,
            goes_out: one.goes_out,
            dash: one.dash,
        },
        TreeDoing::Level => TreeSetting::Level {
            id: needed(one.level, "level")?,
            singular: one.singular,
            plural: one.plural,
            gender: one.gender,
            numbered: one.numbered,
        },
        TreeDoing::AddLevel => TreeSetting::AddLevel {
            singular: needed(one.singular, "singular")?,
            plural: needed(one.plural, "plural")?,
            gender: needed(one.gender, "gender")?,
            numbered: one.numbered.unwrap_or(true),
        },
    };
    Ok(ProposedChange::Tree {
        setting: Box::new(setting),
    })
}
