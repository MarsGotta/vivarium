//! The three reads of what the author and the team have kept, offered to the chat: one memory in full,
//! a search over her memories and a search over Vivarium's own transcripts of her conversations. They
//! only read, and what they return is her words and the team's, as they were written: never a summary
//! by a model, and never an instruction that overrides the rules of the tools.

use rmcp::model::{CallToolResult, JsonObject, Tool};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::store::Directory;
use crate::team::memory::{self, AgentLayer, Layers};
use crate::team::tools::calls::{answer, parse, read_tool, refused, schema};
use crate::team::tools::server::Vivarium;

pub(crate) const READ_MEMORY: &str = "read_memory";
pub(crate) const SEARCH_MEMORY: &str = "search_memory";
pub(crate) const SEARCH_CONVERSATIONS: &str = "search_conversations";

/// The longest search text taken, in characters.
const QUERY_LIMIT: usize = 200;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadMemory {
    /// The memory's name, as the index or a search gives it.
    slug: String,
    /// `space` for a memory that holds in every work, `work` for this work's own. Leave it out to read
    /// the work's when it has that name, else the space's.
    layer: Option<LayerArg>,
}

#[derive(Deserialize, JsonSchema, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum LayerArg {
    Space,
    Work,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Search {
    /// The words to look for. A result holds all of them; capitals and accents do not matter.
    query: String,
}

pub(crate) fn definitions() -> Option<[Tool; 3]> {
    Some([
        read_tool(
            READ_MEMORY,
            "Use this to read in full one memory named in the memory index: an agreement of work, a preference, an open question, a path dropped or a reference.",
            schema::<ReadMemory>()?,
        ),
        read_tool(
            SEARCH_MEMORY,
            "Use this to find what the author agreed or prefers about something: searches the memories of the space and of this work. Gives each match with its name, kind, status and matching line; open one with read_memory.",
            schema::<Search>()?,
        ),
        read_tool(
            SEARCH_CONVERSATIONS,
            "Use this when the author refers to something said before: searches earlier conversations of this work and gives the literal messages, with their conversation, turn and speaker.",
            schema::<Search>()?,
        ),
    ])
}

pub(crate) fn handles(name: &str) -> bool {
    matches!(name, READ_MEMORY | SEARCH_MEMORY | SEARCH_CONVERSATIONS)
}

pub(crate) fn call(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    let Some(work) = server.work_dir() else {
        return refused("the open work has moved");
    };
    match name {
        READ_MEMORY => read_memory(server, work, arguments),
        SEARCH_MEMORY => {
            let (Ok(asked), Ok(layers)) = (query(arguments), Layers::open(work)) else {
                return refused("search_memory takes the words to look for");
            };
            answer(
                serde_json::json!({ "results": memory::memory_hits(&layers, &asked) }).to_string(),
            )
        }
        _ => {
            let Ok(asked) = query(arguments) else {
                return refused("search_conversations takes the words to look for");
            };
            let current = server
                .chat()
                .map(|scope| scope.turn_id().to_owned())
                .unwrap_or_default();
            let results = memory::conversation_hits(work, &asked, &current);
            answer(serde_json::json!({ "results": results }).to_string())
        }
    }
}

/// The words of a search: some, and not a page of them.
fn query(arguments: JsonObject) -> Result<String, ()> {
    let asked = parse::<Search>(arguments).map_err(|_| ())?.query;
    let asked = asked.trim();
    if asked.is_empty() || asked.chars().count() > QUERY_LIMIT {
        return Err(());
    }
    Ok(asked.to_owned())
}

fn read_memory(server: &Vivarium, work: &Directory, arguments: JsonObject) -> CallToolResult {
    let (Ok(asked), Ok(layers)) = (parse::<ReadMemory>(arguments), Layers::open(work)) else {
        return refused("read_memory takes a name and an optional layer");
    };
    let order = match asked.layer {
        Some(LayerArg::Space) => vec![AgentLayer::Space],
        Some(LayerArg::Work) => vec![AgentLayer::Work],
        None => vec![AgentLayer::Work, AgentLayer::Space],
    };
    let mut last = None;
    for layer in order {
        match memory::read_memory(&layers, layer, &asked.slug) {
            Ok(view) => {
                server.note([format!("memoria {}", view.slug)]);
                return answer(
                    serde_json::json!({ "layer": view.layer, "slug": view.slug, "text": view.text })
                        .to_string(),
                );
            }
            Err(error) => last = Some(error),
        }
    }
    refused(last.map_or_else(
        || "there is no such memory".to_owned(),
        |error| error.to_string(),
    ))
}
