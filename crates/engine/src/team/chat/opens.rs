//! «Llévame a…»: the one tool that moves her screen. It only writes down where; the app decides
//! whether her question asked to be taken there, and otherwise offers it as a link.

use std::path::Path;

use rmcp::model::{CallToolResult, JsonObject, Tool, ToolAnnotations};
use schemars::JsonSchema;
use serde::Deserialize;
use vivarium_core::{markdown_prose, split};

use crate::roots;
use crate::store;
use crate::team::chat::run::Scope;
use crate::team::chat::{ChatPlace, ChatPlaceKind, documents};
use crate::team::tools::{Vivarium, answer, parse, refused, schema};
use crate::tree;

pub(crate) const OPEN_IN_APP: &str = "open_in_app";
/// What the tool calls the work's outline, whatever the author calls it.
const OUTLINE: &str = "outline";

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Args {
    /// A branch id from list_branches, a root id from list_roots, or "outline".
    place: String,
    /// Words to show there, copied exactly from the saved text of that place.
    quote: Option<String>,
}

/// A place that exists, with the text a quote of it must be found in.
struct Found {
    kind: ChatPlaceKind,
    id: String,
    label: String,
    source: String,
}

pub(crate) fn definition() -> Option<Tool> {
    Some(
        Tool::new(
            OPEN_IN_APP,
            "Take the author to a part, a root or the outline in the app, at an exact sentence there if you give one. \
             Use it only when her question asks you to open, show or take her somewhere. Otherwise quote the words \
             in your answer and let her open them herself. The app moves when your reply ends, to one place: the \
             last one you asked for.",
            schema::<Args>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    )
}

pub(crate) fn call(
    server: &Vivarium,
    work: &store::Directory,
    scope: &Scope,
    arguments: JsonObject,
) -> CallToolResult {
    let Ok(input) = parse::<Args>(arguments) else {
        return refused("open_in_app takes a place and, if you want, an exact quote of it");
    };
    let Some(found) = find(server, work, &input.place) else {
        return refused("there is no such part, root or outline: take the id from the lists");
    };
    let quote = input.quote.as_deref().map(unquoted);
    // She may be taken to a root she keeps from the team; what it says is not told, not even whether some
    // words are there.
    if quote.is_some() && found.kind == ChatPlaceKind::Root && roots::withheld(&found.source) {
        return refused("the author set that root to never go to the team: leave the quote out");
    }
    if quote.is_some_and(|quote| !holds(&found.source, quote)) {
        return refused(
            "those words are not in the saved text of that place: copy them exactly, or leave the quote out",
        );
    }
    scope.open(ChatPlace {
        kind: found.kind,
        id: found.id,
        label: found.label,
        quote: quote.map(str::to_owned),
    });
    answer("the app will take her there when your reply ends")
}

/// The place the model named, only among the ones the work lists: an id is never used as a path
/// before it has been found there.
fn find(server: &Vivarium, work: &store::Directory, id: &str) -> Option<Found> {
    if id == OUTLINE || id == documents::OUTLINE {
        let label = documents::label(work, &server.kit, documents::OUTLINE)?;
        let bytes = work.read(Path::new(documents::OUTLINE)).ok()?;
        return Some(Found {
            kind: ChatPlaceKind::Document,
            id: documents::OUTLINE.to_owned(),
            label,
            source: String::from_utf8(bytes).ok()?,
        });
    }
    let root = roots::root_sources(work)
        .into_iter()
        .find(|root| root.id == id);
    if let Some(root) = root {
        return Some(Found {
            kind: ChatPlaceKind::Root,
            id: root.id,
            label: root.name,
            source: root.source,
        });
    }
    let node = tree::scan_open(work, &server.kit)
        .into_iter()
        .find(|node| node.id == id)?;
    let source = documents::source(work, &node.id).ok()?;
    Some(Found {
        kind: ChatPlaceKind::Branch,
        id: node.id,
        label: node.label,
        source,
    })
}

/// The words without the quotation marks a model puts around them.
fn unquoted(quote: &str) -> &str {
    quote.trim().trim_matches(['«', '»', '"', '“', '”']).trim()
}

/// Whether the body says `quote`, as written or as read without its Markdown; how its lines are
/// wrapped does not matter.
fn holds(source: &str, quote: &str) -> bool {
    let flat = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let quote = flat(quote);
    let body = split(source).body;
    !quote.is_empty()
        && (flat(body).contains(&quote) || flat(&markdown_prose(body)).contains(&quote))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART_2: &str = "branches/ep3-harvest-festival/ch-05-iris/part-2.md";

    type Outcome = Result<(), Box<dyn std::error::Error>>;

    fn arguments(value: serde_json::Value) -> JsonObject {
        value.as_object().cloned().unwrap_or_default()
    }

    /// A chat on the second part of a work with one root, and what `open_in_app` left after `calls`.
    fn opened(
        calls: &[serde_json::Value],
    ) -> Result<(Vec<bool>, Option<ChatPlace>), Box<dyn std::error::Error>> {
        let run = crate::team::api::tests::tool_server::opened()?;
        let server = run.tools().ok_or("no server")?;
        let folder = server.directory().path().join("roots/objects");
        std::fs::create_dir_all(&folder)?;
        std::fs::write(
            folder.join("campana.md"),
            "---\ntype: Object\ntitle: La campana\n---\n\nSuena *dos veces*\nantes de la niebla.\n",
        )?;
        std::fs::write(
            server
                .directory()
                .path()
                .join(crate::team::chat::documents::OUTLINE),
            "---\ntype: Outline\ntitle: Escaleta\n---\n\n- El faro se apaga.\n",
        )?;
        let chat = server.chatting(PART_2, "turn").ok_or("no chat")?;
        let refused = calls
            .iter()
            .map(|call| {
                let (result, _) = chat.call_as_agent(OPEN_IN_APP, arguments(call.clone()));
                result.is_error == Some(true)
            })
            .collect();
        let place = chat.chat().and_then(|scope| scope.opened());
        Ok((refused, place))
    }

    #[test]
    fn a_root_opens_with_words_it_holds_however_its_lines_are_wrapped() -> Outcome {
        let (refused, place) = opened(&[serde_json::json!({
            "place": "roots/objects/campana.md",
            "quote": "«Suena dos veces antes de la niebla.»"
        })])?;
        assert_eq!(refused, [false]);
        let place = place.ok_or("nothing opens")?;
        assert_eq!(place.kind, ChatPlaceKind::Root);
        assert_eq!(place.label, "La campana");
        assert_eq!(
            place.quote.as_deref(),
            Some("Suena dos veces antes de la niebla.")
        );
        Ok(())
    }

    #[test]
    fn a_quote_that_is_not_there_and_an_id_that_is_not_listed_are_refused() -> Outcome {
        let (refused, place) = opened(&[
            serde_json::json!({ "place": "roots/objects/campana.md", "quote": "Suena tres veces" }),
            serde_json::json!({ "place": "../outside.md" }),
            serde_json::json!({ "place": "roots/objects/faro.md" }),
            serde_json::json!({}),
        ])?;
        assert_eq!(refused, [true, true, true, true]);
        assert_eq!(place, None);
        Ok(())
    }

    #[test]
    fn a_root_kept_from_the_team_opens_and_says_nothing_of_its_words() -> Outcome {
        let secret = "roots/objects/diario.md";
        let run = crate::team::api::tests::tool_server::opened()?;
        let server = run.tools().ok_or("no server")?;
        let folder = server.directory().path().join("roots/objects");
        std::fs::create_dir_all(&folder)?;
        std::fs::write(
            folder.join("diario.md"),
            "---\ntype: Object\ntitle: El diario\nx-vivarium-context: never\n---\n\nLo que calla.\n",
        )?;
        let chat = server.chatting(PART_2, "turn").ok_or("no chat")?;
        let mut said = Vec::new();
        for quote in ["Lo que calla.", "Otra cosa."] {
            let call = serde_json::json!({ "place": secret, "quote": quote });
            let (result, _) = chat.call_as_agent(OPEN_IN_APP, arguments(call));
            assert_eq!(result.is_error, Some(true));
            said.push(format!("{:?}", result.content));
        }
        assert_eq!(
            said[0], said[1],
            "the same answer whether the words are there or not"
        );
        let (result, _) = chat.call_as_agent(
            OPEN_IN_APP,
            arguments(serde_json::json!({ "place": secret })),
        );
        assert_ne!(result.is_error, Some(true));
        Ok(())
    }

    #[test]
    fn one_place_a_reply_the_last_one_wins() -> Outcome {
        let (refused, place) = opened(&[
            serde_json::json!({ "place": "roots/objects/campana.md" }),
            serde_json::json!({ "place": PART_2 }),
            serde_json::json!({ "place": "outline" }),
        ])?;
        assert_eq!(refused, [false, false, false]);
        let place = place.ok_or("nothing opens")?;
        assert_eq!(place.kind, ChatPlaceKind::Document);
        assert_eq!(place.id, crate::team::chat::documents::OUTLINE);
        Ok(())
    }

    #[test]
    fn only_a_chat_is_offered_it_and_it_is_not_a_read() -> Outcome {
        let run = crate::team::api::tests::tool_server::opened()?;
        let server = run.tools().ok_or("no server")?;
        let has = |tools: &[(String, bool)]| tools.iter().any(|(name, _)| name == OPEN_IN_APP);
        assert!(!has(&server.offered()));
        let chat = server.chatting(PART_2, "turn").ok_or("no chat")?;
        assert!(chat.offered().contains(&(OPEN_IN_APP.to_owned(), false)));
        let mut drafting = Scope::for_test(PART_2, "turn");
        drafting.drafting = true;
        let server = run.tools().ok_or("no server")?;
        let draft = server
            .for_chat(std::sync::Arc::new(drafting))
            .ok_or("no draft")?;
        assert!(!has(&draft.offered()));
        Ok(())
    }
}
