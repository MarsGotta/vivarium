//! The two reads of the author's skills, offered wherever a run is editorial: the chat, the review
//! and the close. They only read, and what they read is the author's method for the model to follow.

use rmcp::model::{CallToolResult, JsonObject, Tool};
use schemars::JsonSchema;
use serde::Deserialize;

use super::Vivarium;
use super::tools::{answer, empty_schema, parse, read_tool, refused, schema};
use crate::skills::Skills;

pub(super) const LIST_SKILLS: &str = "list_skills";
pub(super) const READ_SKILL: &str = "read_skill";

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadSkill {
    /// The skill's or guide's name, as list_skills gives it.
    name: String,
    /// A text file (.md or .txt) inside that skill's folder, such as references/example.md. Leave it
    /// out to read the skill's SKILL.md.
    path: Option<String>,
    /// Where to go on, in bytes, when an answer said it was truncated.
    offset: Option<usize>,
}

pub(super) fn definitions() -> Option<[Tool; 2]> {
    Some([
        read_tool(
            LIST_SKILLS,
            "The author's skills and her guides of the craft: each with its name, its kind (skill, a folder, or guide, a single file), what it is for, where it comes from (the open work or the space) and whether the author wants it read every turn (always) or when it fits (whenNeeded). Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_SKILL,
            "Reads one of the author's skills: its SKILL.md, or with path one .md or .txt file inside its folder; or one of her guides, a single file, which takes no path. Nothing is run and nothing is changed. Long files come in parts: follow the offset the answer gives.",
            schema::<ReadSkill>()?,
        ),
    ])
}

pub(super) fn handles(name: &str) -> bool {
    matches!(name, LIST_SKILLS | READ_SKILL)
}

pub(super) fn call(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    let Some(work) = server.work_dir() else {
        return refused("the open work has moved");
    };
    let skills = match Skills::open(work) {
        Ok(skills) => skills,
        Err(error) => return refused(error.to_string()),
    };
    if name == LIST_SKILLS {
        return if arguments.is_empty() {
            answer(serde_json::json!({ "skills": skills.offered() }).to_string())
        } else {
            refused("list_skills takes no arguments")
        };
    }
    let Ok(asked) = parse::<ReadSkill>(arguments) else {
        return refused("read_skill takes a name, an optional path and an optional offset");
    };
    match skills.read(
        &asked.name,
        asked.path.as_deref(),
        asked.offset.unwrap_or(0),
    ) {
        Ok(page) => {
            if let Some(chat) = server.chat() {
                chat.reading([page.skill]);
            }
            answer(page.text)
        }
        Err(error) => refused(error.to_string()),
    }
}
