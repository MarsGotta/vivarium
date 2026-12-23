//! Draft proposals are staged in memory until the restricted run passes the integrity check.

use rmcp::model::{CallToolResult, JsonObject, Tool, ToolAnnotations};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{BlockKind, Document};

use super::{
    chat::Scope,
    tools::{answer, parse, refused, schema},
};

pub(super) const PROPOSE: &str = "propose_draft";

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

pub(super) fn definition() -> Option<Tool> {
    Some(
        Tool::new(
            PROPOSE,
            "Use this once, to hand over the draft you wrote: editable prose with a note of what it moves forward, invents and decides. The author decides whether to use it.",
            schema::<Proposal>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    )
}

pub(super) fn propose(scope: &Scope, arguments: JsonObject) -> CallToolResult {
    let Ok(input) = parse::<Proposal>(arguments) else {
        return refused("provide the prose and the three parts of the note");
    };
    let Some(proposal) = input.validate() else {
        return refused("provide editable paragraphs and a complete note");
    };
    if scope.stage_draft(proposal) {
        answer("draft staged for the author")
    } else {
        refused("only one draft is allowed per request")
    }
}

impl Proposal {
    fn validate(self) -> Option<DraftProposal> {
        if !valid(&self.prose, 65_536)
            || [&self.advances, &self.invented, &self.decided]
                .into_iter()
                .any(|text| !valid(text, 4_096))
        {
            return None;
        }
        let document = Document::parse(self.prose.trim().to_owned());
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
