//! What a model asks, in its words, turned into the change the app would make: names and numbers into
//! ids, ids into the references a root writes, and «the value that says this» into its place.

use std::path::Path;

use rmcp::model::JsonObject;
use serde::Deserialize;
use serde_json::Value;
use vivarium_core::{Holds, Property, loose, properties_of, read_front, split};

use crate::roots;
use crate::roots::property_views::PropertyValueView;
use crate::store::{Directory, layout};
use crate::team::chat::changes;
use crate::team::chat::run::Scope;
use crate::team::proposals::{Looker, NewProperty, ProposedChange, RootEdit};
use crate::team::tools::{Kind, Vivarium, only_named as only};

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum RootAction {
    New,
    Rename,
    AddAlias,
    RemoveAlias,
    Order,
    Line,
    Template,
    Move,
    Retire,
    BringBack,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RootAsked {
    action: RootAction,
    before: Option<String>,
    /// The root, by id or name. Not for new.
    root: Option<String>,
    /// For new and template: a template's id, as `list_roots` gives types.
    template: Option<String>,
    /// For new, rename and add_alias: the name.
    name: Option<String>,
    /// For new and line: its one line.
    line: Option<String>,
    /// For new: its text, in Markdown.
    text: Option<String>,
    /// For move: the group's folder.
    group: Option<String>,
    /// For retire: the root that takes its place, when one does.
    replacement: Option<String>,
    /// For new: what it says from the start.
    properties: Option<Vec<NewAsked>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewAsked {
    name: String,
    /// text, list, option, root, moment, who-knows or text-per-root; only when the template lacks it.
    holds: Option<String>,
    /// One word or sentence; several for a list or for roots.
    words: Vec<String>,
}

/// Turns what the model names into what the app writes.
pub(crate) struct Named<'a> {
    server: &'a Vivarium,
    work: &'a Directory,
    /// The roots as the changes of the call before this one would leave them.
    looker: &'a Looker<'a>,
}

impl<'a> Named<'a> {
    pub(crate) fn new(server: &'a Vivarium, work: &'a Directory, looker: &'a Looker<'a>) -> Self {
        Self {
            server,
            work,
            looker,
        }
    }

    /// The properties the root says once the changes before this one are made.
    fn properties_at(&self, root: &str) -> Vec<Property> {
        let source = self.looker.root(root).ok();
        source.map_or_else(Vec::new, |source| {
            let turned = roots::turned(&source);
            read_front(split(&turned).front).map_or_else(Vec::new, |data| properties_of(&data))
        })
    }

    fn root(&self, given: &str) -> Result<String, String> {
        Ok(only(self.server, self.work, given, Kind::Root)?.unwrap_or_else(|| given.to_owned()))
    }

    /// A root kept from the team is answered as one that is not there, before anything of it is read.
    fn shown(&self, root: &str) -> Result<(), String> {
        let there =
            layout::is_root_file(Path::new(root)) && !roots::kept_from_team(self.work, root);
        there
            .then_some(())
            .ok_or_else(|| format!("there is no root with the id {root}"))
    }

    /// The id of the root or the part the model names.
    fn id(&self, given: &str, kind: Kind) -> Result<String, String> {
        Ok(only(self.server, self.work, given, kind)?.unwrap_or_else(|| given.to_owned()))
    }

    /// How the root at `from` writes the root or the part the model names.
    fn reference(&self, from: &str, given: &str, kind: Kind) -> Result<String, String> {
        let id = only(self.server, self.work, given, kind)?.unwrap_or_else(|| given.to_owned());
        Ok(reference_to(from, &id))
    }
}

/// The reference the root at `from` writes to reach `to`, as the screen writes it.
fn reference_to(from: &str, to: &str) -> String {
    let base: Vec<&str> = from.split('/').collect();
    let base = &base[..base.len().saturating_sub(1)];
    let target: Vec<&str> = to.split('/').collect();
    let shared = base
        .iter()
        .zip(&target[..target.len().saturating_sub(1)])
        .take_while(|(left, right)| left == right)
        .count();
    let up = std::iter::repeat_n("..", base.len() - shared);
    let lead = (base.len() == shared).then_some(".");
    lead.into_iter()
        .chain(up)
        .chain(target[shared..].iter().copied())
        .collect::<Vec<_>>()
        .join("/")
}

fn needed<T>(value: Option<T>, what: &str) -> Result<T, String> {
    value.ok_or_else(|| format!("that change takes {what}"))
}

fn root(named: &Named<'_>, scope: &Scope, one: RootAsked) -> Result<ProposedChange, String> {
    if one.action == RootAction::New {
        return new_root(named, scope, one);
    }
    let root = named.root(&needed(one.root.clone(), "root")?)?;
    let edit = edit(named, one.action, one)?;
    Ok(ProposedChange::Root { root, edit })
}

fn parsed<T: serde::de::DeserializeOwned>(asked: JsonObject) -> Result<T, String> {
    serde_json::from_value(Value::Object(asked)).map_err(|error| error.to_string())
}

/// The change the app would make, from what the model asks: its `kind` is an area and an action.
pub(crate) fn change(
    named: &Named<'_>,
    scope: &Scope,
    mut one: JsonObject,
) -> Result<ProposedChange, String> {
    let kind = one.remove("kind");
    let (area, action) = kind
        .as_ref()
        .and_then(Value::as_str)
        .and_then(|kind| kind.split_once('.'))
        .ok_or_else(|| "give its kind".to_owned())?;
    one.insert("action".to_owned(), Value::String(action.to_owned()));
    match area {
        "root" => root(named, scope, parsed(one)?),
        "property" => changes::asked::property::property(named, parsed(one)?),
        "find" => changes::asked::discovery::discovery(named, parsed(one)?),
        _ => of_tree(named, (area, one)),
    }
}

fn of_tree(named: &Named<'_>, (area, one): (&str, JsonObject)) -> Result<ProposedChange, String> {
    match area {
        "part" => changes::asked::parts::part(named, parsed(one)?),
        "outline" => changes::asked::parts::outline(named, parsed(one)?),
        "scene" => changes::asked::passage::scene(named, parsed(one)?),
        "note" => changes::asked::passage::note(named, parsed(one)?),
        _ => of_settings((area, one)),
    }
}

fn of_settings((area, one): (&str, JsonObject)) -> Result<ProposedChange, String> {
    match area {
        "template" => changes::asked::settings::template(parsed(one)?),
        "tree" => changes::asked::settings::tree(parsed(one)?),
        _ => Err("there is no such kind".to_owned()),
    }
}

fn edit(named: &Named<'_>, action: RootAction, one: RootAsked) -> Result<RootEdit, String> {
    Ok(match action {
        RootAction::Retire => RootEdit::Retire {
            replacement: one
                .replacement
                .map(|other| named.root(&other))
                .transpose()?,
        },
        RootAction::New | RootAction::BringBack => RootEdit::BringBack,
        _ => worded(named, action, one)?,
    })
}

/// A change that is said with words of its own.
fn worded(named: &Named<'_>, action: RootAction, one: RootAsked) -> Result<RootEdit, String> {
    Ok(match action {
        RootAction::Line => RootEdit::Line {
            words: needed(one.line, "line")?,
        },
        RootAction::Template => RootEdit::Template {
            template: needed(one.template, "template")?,
        },
        RootAction::Move | RootAction::Order => placed(named, action, one)?,
        RootAction::AddAlias | RootAction::RemoveAlias => alias(action, needed(one.name, "name")?),
        _ => RootEdit::Rename {
            to: needed(one.name, "name")?,
        },
    })
}

fn new_root(named: &Named<'_>, scope: &Scope, one: RootAsked) -> Result<ProposedChange, String> {
    let template = needed(one.template, "template")?;
    let name = needed(one.name, "name")?;
    let kind = scope.root_types.iter().find(|kind| kind.id == template);
    // Where the new root will be, for what it says relatively.
    let at = format!(
        "roots/{}/new.md",
        kind.map_or("", |kind| kind.folder.as_str())
    );
    let shipped = kind.map_or_else(Vec::new, |kind| {
        let source = roots::turned(&roots::template(kind, &name, "2000-01-01"));
        read_front(split(&source).front).map_or_else(Vec::new, |data| properties_of(&data))
    });
    let properties = one
        .properties
        .unwrap_or_default()
        .into_iter()
        .map(|asked| new_property(named, &at, &shipped, asked))
        .collect::<Result<_, _>>()?;
    Ok(ProposedChange::NewRoot {
        template,
        name,
        line: one.line,
        text: one.text,
        properties,
    })
}

fn new_property(
    named: &Named<'_>,
    at: &str,
    shipped: &[Property],
    asked: NewAsked,
) -> Result<NewProperty, String> {
    let known = shipped
        .iter()
        .find(|one| loose(&one.name) == loose(&asked.name));
    let holds = known.map_or_else(
        || asked.holds.unwrap_or_else(|| "text".to_owned()),
        |one| one.holds.word().to_owned(),
    );
    let mut words = asked.words;
    if Holds::read(&holds) == Holds::Root {
        words = words
            .iter()
            .map(|word| named.reference(at, word, Kind::Root))
            .collect::<Result<_, _>>()?;
    }
    Ok(NewProperty {
        name: known.map_or(asked.name, |one| one.name.clone()),
        holds,
        value: PropertyValueView {
            words,
            ..PropertyValueView::default()
        },
    })
}

/// Where it goes: a group of its template, or before another one in the story.
fn placed(named: &Named<'_>, action: RootAction, one: RootAsked) -> Result<RootEdit, String> {
    if action == RootAction::Move {
        let group = needed(one.group, "group")?;
        return Ok(RootEdit::Move { group });
    }
    let before = one.before.map(|before| named.root(&before)).transpose()?;
    Ok(RootEdit::Order { before })
}

fn alias(action: RootAction, alias: String) -> RootEdit {
    if action == RootAction::RemoveAlias {
        RootEdit::RemoveAlias { alias }
    } else {
        RootEdit::AddAlias { alias }
    }
}

#[cfg(test)]
mod tests {
    use crate::team::chat::changes::asked::reference_to;

    #[test]
    fn a_reference_is_written_as_the_screen_writes_it() {
        let from = "roots/characters/nora.md";
        assert_eq!(reference_to(from, "roots/characters/iris.md"), "./iris.md");
        assert_eq!(
            reference_to(from, "roots/places/quay.md"),
            "../places/quay.md"
        );
        assert_eq!(
            reference_to(from, "branches/ep1/part-1.md"),
            "../../branches/ep1/part-1.md"
        );
    }
}

mod discovery;
mod parts;
mod passage;
mod property;
mod settings;
