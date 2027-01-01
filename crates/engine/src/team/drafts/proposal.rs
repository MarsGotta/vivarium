//! Draft proposals are staged in memory until the restricted run passes the integrity check.

use rmcp::model::{CallToolResult, JsonObject, Tool, ToolAnnotations};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{BlockKind, Document};

use crate::team::chat::Scope;
use crate::team::proposals;
use crate::team::tools::{Vivarium, answer, parse, refused, schema};
use crate::tree;

pub(crate) const PROPOSE: &str = "propose_draft";

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
pub struct DraftNote {
    pub advances: String,
    pub invented: String,
    pub decided: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Proposal {
    /// The proposed prose in Markdown paragraphs, using only bold and italic.
    prose: String,
    /// In Spanish, what the draft moves forward.
    advances: String,
    /// In Spanish, what the draft invents, or that it invents nothing.
    invented: String,
    /// In Spanish, what the draft decides without asking, or that it makes no such decisions.
    decided: String,
}

pub(crate) struct DraftProposal {
    pub(crate) document: Document,
    pub(crate) note: DraftNote,
}

pub(crate) fn definition() -> Option<Tool> {
    Some(
        Tool::new(
            PROPOSE,
            "Use this once, to hand over the draft you wrote: editable prose with a note of what it moves forward, invents and decides. The author decides whether to use it.",
            schema::<Proposal>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    )
}

pub(crate) fn propose(server: &Vivarium, scope: &Scope, arguments: JsonObject) -> CallToolResult {
    let Ok(input) = parse::<Proposal>(arguments) else {
        return refused("provide the prose and the three parts of the note");
    };
    let part = server.work_dir().and_then(|work| scope.part_now(work));
    let verse = server
        .work_dir()
        .zip(part.as_deref())
        .is_some_and(|(work, part)| tree::is_verse(work.path(), part));
    let Some(mut proposal) = input.validate(verse) else {
        return refused("provide editable paragraphs and a complete note");
    };
    let check = checked(server, part.as_deref(), proposal.document.source());
    let Some(branch) = part.as_deref() else {
        return refused("a draft needs the part it is for");
    };
    match server
        .asked()
        .judge(branch, proposal.document.source(), &check)
    {
        Ok(warning) => {
            proposal.note.decided = proposals::fault_warned(&proposal.note.decided, warning)
        }
        Err(why) => return refused(why),
    }
    if scope.stage_draft(proposal) {
        answer(proposals::fault_noted(
            "draft staged for the author",
            &check,
        ))
    } else {
        refused("only one draft is allowed per request")
    }
}

/// What the draft would add to the part: it goes after what is written.
fn checked(server: &Vivarium, part: Option<&str>, prose: &str) -> proposals::Check {
    let Some(work) = server.work_dir() else {
        return proposals::Check::default();
    };
    let before = work
        .read(std::path::Path::new(part.unwrap_or_default()))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default();
    let after = format!("{}\n\n{prose}\n", before.trim_end());
    proposals::fault_prose(work, &server.kit).added(&before, &after)
}

impl Proposal {
    /// The proposal read as the part it is for is read: in a poem each of its lines is a line.
    fn validate(self, verse: bool) -> Option<DraftProposal> {
        if !valid(&self.prose, 65_536)
            || [&self.advances, &self.invented, &self.decided]
                .into_iter()
                .any(|text| !valid(text, 4_096))
        {
            return None;
        }
        // What indents the first line of a poem is the author's kind of thing to say, so it stays.
        let prose = if verse {
            self.prose.trim_start_matches(['\r', '\n']).trim_end()
        } else {
            self.prose.trim()
        };
        let document = Document::parse_as(prose.to_owned(), verse);
        if !document.front().is_empty()
            || document.blocks().is_empty()
            || !document
                .blocks()
                .iter()
                .all(|block| block.kind == BlockKind::Paragraph)
        {
            return None;
        }
        Some(DraftProposal {
            document,
            note: DraftNote {
                advances: self.advances,
                invented: self.invented,
                decided: self.decided,
            },
        })
    }
}

fn valid(text: &str, max: usize) -> bool {
    text.len() <= max
        && !text.trim().is_empty()
        && !text
            .chars()
            .any(|ch| ch.is_control() && !matches!(ch, '\r' | '\n' | '\t'))
}
