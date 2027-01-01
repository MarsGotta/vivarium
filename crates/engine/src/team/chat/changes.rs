//! The tools that propose a change the app itself would make: a new root or something of one, and any
//! change to its properties and connections. What the model names is turned into the ids and references
//! the app writes, the change is looked at on the work, and what is wrong is said at once; a card is
//! staged only when every change of the call could be applied now.

use rmcp::model::{CallToolResult, JsonObject, Tool, ToolAnnotations};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::base::random;
use crate::store::Directory;
use crate::story::discoveries::DiscoveryChange;
use crate::team::chat::run::Scope;
use crate::team::chat::{ChatDecision, changes};
use crate::team::proposals::{ChangeCard, ChangeItem, Looker, ProposedChange};
use crate::team::tools::{self, Vivarium, answer, parse, refused};

/// The one tool of the changes the app itself would make.
pub(crate) const PROPOSE_IN_APP: &str = "propose_in_app";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Proposed {
    rationale: String,
    changes: Vec<JsonObject>,
}

/// Each kind with the fields it takes; `?` marks the ones that can be left out.
const KINDS: &str = "\
root.new template name line? text? properties?[{name,holds?,words}]; root.rename root name; \
root.add_alias root name; root.remove_alias root name; root.line root line; root.template root template; root.move root group; \
root.retire root replacement?; root.bring_back root
property.add root name holds(text|list|option|root|moment|who-knows|text-per-root); \
property.put root name words since?(part) of?(root) who?(root|reader, words knows|suspects|not-yet); \
property.replace as put with old_words? old_since?; property.remove_value root name old_words? old_since?; \
property.rename root name to; property.options root name options; property.remove root name; \
property.connect root with label since?; property.disconnect root with; property.label root label since?
find.place root who know? part?; find.stage root who know; find.remove root who; \
find.believes root who words(one string); find.add root who property?; find.stand root who know part; \
find.reached root who know part quote? property?
part.new parent? type? name?; part.rename part name; part.move part how(up|down|before|after|into) target?; \
part.type part type?; part.date part day? (planned delivery); part.point_of_view part root?
outline.summary part text; outline.narrator part name; outline.story_day part day; \
outline.add_unit parent before?; outline.add_group; outline.group part name? text? day?; \
outline.duplicate part; outline.thread name marks[{part,strength 1-3}]; outline.scheme stations[{name,units}] \
scene.split part after(words of the paragraph it starts after); scene.join part scene(from 0); \
scene.set part scene when? place? type?; scene.who part scene root there?(omit: the names say)
note.new title? text; note.entry type title about?(part); note.decide text; note.change note(id) title? text?; \
note.mark note mark(settled|retired|restored); root.order root before?(in the story's order) \
template.new title group? from?(template); template.rename template title group?; \
template.arrange template places[{name,shown}](all); template.add_property template name holds help? options?; \
template.change_property template name to? help? options?; template.holds template name holds; \
template.remove_property template name; template.reset template
tree.set numbers?(3.2|none) outline_name? material_name? released?(together|installments) goes_out?(all|text) \
dash?(list|dialogue); tree.level level(id) singular? plural? gender?(masculine|feminine) numbered?; \
tree.add_level singular plural gender numbered?";

/// The fields of every kind, with their JSON types; `KINDS` says which each takes.
fn fields() -> Value {
    let (text, list) = (
        json!({"type": "string"}),
        json!({"type": "array", "items": {"type": "string"}}),
    );
    let objects = json!({"type": "array", "items": {"type": "object"}});
    let mut fields = serde_json::Map::new();
    let strings = "root part parent before target template name line text group replacement holds \
                   since of who old_since to with label know quote property how type day \
                   after when place note title about mark from holds help \
                   numbers outline_name material_name released goes_out dash level singular plural gender";
    for name in strings.split_whitespace() {
        fields.insert(name.to_owned(), text.clone());
    }
    for name in ["old_words", "options"] {
        fields.insert(name.to_owned(), list.clone());
    }
    for name in ["properties", "marks", "stations", "places"] {
        fields.insert(name.to_owned(), objects.clone());
    }
    fields.insert("scene".to_owned(), json!({"type": "integer"}));
    fields.insert("there".to_owned(), json!({"type": "boolean"}));
    fields.insert("numbered".to_owned(), json!({"type": "boolean"}));
    // A list, except for what someone believes.
    fields.insert("words".to_owned(), json!({"type": ["array", "string"]}));
    fields.insert("kind".to_owned(), text);
    Value::Object(fields)
}

pub(crate) fn definitions() -> Option<[Tool; 1]> {
    let schema = json!({
        "type": "object",
        "properties": {
            "rationale": {"type": "string", "description": "Why, in a short sentence for the author."},
            "changes": {
                "type": "array",
                "description": format!("Applied in this order. Kinds and their fields:\n{KINDS}"),
                "items": {"type": "object", "properties": fields(), "required": ["kind"]},
            },
        },
        "required": ["rationale", "changes"],
    });
    let description = "Use this to offer changes the app itself makes, as one card that waits for the author. Name roots and parts by id, name or number; days are YYYY-MM-DD. Read a root before changing it, and read_knowledge before find.*; a root's text and a plan are changed with propose_document.";
    let Value::Object(schema) = schema else {
        return None;
    };
    Some([Tool::new(PROPOSE_IN_APP, description, schema)
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false))])
}

pub(crate) fn call(
    server: &Vivarium,
    work: &Directory,
    scope: &Scope,
    arguments: JsonObject,
) -> CallToolResult {
    let staged = parse::<Proposed>(arguments)
        .map_err(|error| error.to_string())
        .and_then(|input| card(server, work, scope, input));
    match staged {
        Ok(card) => {
            scope.stage_changes(card);
            answer("proposal staged: nothing changes unless the author accepts it")
        }
        Err(why) => refused(why),
    }
}

/// The card of the changes, each translated and looked at over what the ones before it would leave.
fn card(
    server: &Vivarium,
    work: &Directory,
    scope: &Scope,
    asked: Proposed,
) -> Result<ChangeCard, String> {
    let Proposed { rationale, changes } = asked;
    if changes.is_empty() || rationale.trim().is_empty() {
        return Err("give a rationale and at least one change".to_owned());
    }
    let waiting = waiting(work, scope);
    let mut looker = Looker::new(work, &server.kit, &scope.root_types).for_team();
    let mut items = Vec::new();
    for (at, one) in changes.into_iter().enumerate() {
        let named = changes::asked::Named::new(server, work, &looker);
        let item = changes::asked::change(&named, scope, one)
            .and_then(|change| item(server, &mut looker, &waiting, change))
            .map_err(|why| format!("change {}: {why}. Nothing was proposed", at + 1))?;
        items.push(item);
    }
    let id = random::uuid().map_err(|error| error.to_string())?;
    Ok(ChangeCard {
        id,
        rationale,
        items,
    })
}

/// The change as the card keeps it, when it could be applied now.
fn item(
    server: &Vivarium,
    looker: &mut Looker<'_>,
    waiting: &[ProposedChange],
    change: ProposedChange,
) -> Result<ChangeItem, String> {
    ready(server, looker, &change)?;
    if waiting.contains(&change) {
        return Err("that change already waits for the author".to_owned());
    }
    let looked = looker.look(&change).map_err(|refusal| refusal.why)?;
    Ok(ChangeItem {
        change,
        status: ChatDecision::Open,
        names: looked.names,
        before: looked.before,
        seen: looked.seen,
        blocked: None,
        undoable: false,
        token: None,
    })
}

/// Whether what a change touches may be spoken of, and was read: first the one, then the other, so
/// that what she keeps back is never asked for. What a change only refers to is looked at with it.
fn ready(server: &Vivarium, looker: &Looker<'_>, change: &ProposedChange) -> Result<(), String> {
    if let Some(root) = change.root() {
        looker.shown(root).map_err(|refusal| refusal.why)?;
    }
    if let ProposedChange::Note { note: Some(id), .. } = change {
        looker.entry_shown(id).map_err(|refusal| refusal.why)?;
    }
    let read = |tool| tools::the_read(server, tool);
    let file = |id: &str| tools::the_file(server, id);
    let needed = match change {
        ProposedChange::Root { root, .. } | ProposedChange::Property { root, .. } => {
            [file(root), None]
        }
        ProposedChange::Discovery { root, change } => [
            file(root).or_else(|| read("read_knowledge")),
            quoted_part(change).and_then(file),
        ],
        ProposedChange::Note { note: Some(_), .. } => [read("read_notebook"), None],
        ProposedChange::Scene { part, .. } => [file(part), None],
        ProposedChange::Outline { .. } => [file("outline.md"), None],
        ProposedChange::NewRoot { .. }
        | ProposedChange::Note { note: None, .. }
        | ProposedChange::Part { .. }
        | ProposedChange::Template { .. }
        | ProposedChange::Tree { .. }
        | ProposedChange::Unknown(_) => [None, None],
    };
    let missing = needed.into_iter().flatten().next();
    missing.map_or(Ok(()), |read| Err(format!("first {read}")))
}

/// The part whose sentence a change quotes.
fn quoted_part(change: &DiscoveryChange) -> Option<&str> {
    match change {
        DiscoveryChange::Reached {
            part,
            quote: Some(_),
            ..
        } => Some(part),
        _ => None,
    }
}

/// The changes that wait for her, in this reply or in any conversation of the work.
fn waiting(work: &Directory, scope: &Scope) -> Vec<ProposedChange> {
    let kept = crate::team::chat::list(work, None).unwrap_or_default();
    let cards = kept
        .into_iter()
        .flat_map(|conversation| conversation.turns)
        .flat_map(|turn| turn.changes)
        .chain(scope.staged_changes());
    cards
        .flat_map(|card| card.items)
        .filter(|item| item.status == ChatDecision::Open)
        .map(|item| item.change)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    #[test]
    fn every_field_of_a_change_is_a_word_and_every_kind_is_said_once() {
        let fields = fields();
        let names = fields
            .as_object()
            .into_iter()
            .flat_map(|fields| fields.keys());
        let odd: Vec<&String> = names
            .filter(|name| !name.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
            .collect();
        assert!(odd.is_empty(), "{odd:?}");
        let mut said: BTreeMap<&str, usize> = BTreeMap::new();
        for word in KINDS.split_whitespace() {
            let kind = word.split_once('.').is_some_and(|(of, does)| {
                let lower = |part: &str| part.chars().all(|c| c.is_ascii_lowercase() || c == '_');
                !of.is_empty() && !does.is_empty() && lower(of) && lower(does)
            });
            if kind {
                *said.entry(word).or_default() += 1;
            }
        }
        said.retain(|_, times| *times > 1);
        assert!(said.is_empty(), "{said:?}");
    }
}

mod asked;
