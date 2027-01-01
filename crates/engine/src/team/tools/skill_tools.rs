//! The two reads of the author's skills, offered wherever a run is editorial: the chat, the review
//! and the close. They only read, and what they read is the author's method for the model to follow.

use rmcp::model::{CallToolResult, JsonObject, Tool};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::team::memory::Skills;
use crate::team::tools::calls::{answer, empty_schema, parse, read_tool, refused, schema};
use crate::team::tools::server::Vivarium;

pub(crate) const LIST_SKILLS: &str = "list_skills";
pub(crate) const READ_SKILL: &str = "read_skill";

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

pub(crate) fn definitions() -> Option<[Tool; 2]> {
    Some([
        read_tool(
            LIST_SKILLS,
            "Use this to see which skills and craft guides the author has before you work: each with its name, kind, what it is for, where it comes from and whether she wants it read every turn or when it fits. Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_SKILL,
            "Use this when a skill or guide from list_skills fits the task: reads its SKILL.md, a .md or .txt file inside it (with path), or a guide (no path). Long files come in parts: follow the offset the answer gives. Nothing is run or changed.",
            schema::<ReadSkill>()?,
        ),
    ])
}

pub(crate) fn handles(name: &str) -> bool {
    matches!(name, LIST_SKILLS | READ_SKILL)
}

pub(crate) fn call(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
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
            server.note([page.skill]);
            answer(page.text)
        }
        Err(error) => refused(error.to_string()),
    }
}
