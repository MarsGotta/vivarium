//! What the author changed or turned down of what her assistants proposed, added line by line to the work's
//! `.vivarium/agent/corrections.jsonl` and never rewritten.

use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use crate::base::trouble_log::Heeded;
use crate::store::outcomes::{FOLDER, append, kept};
use crate::store::{Directory, Store};

pub(crate) const FILE: &str = "corrections.jsonl";

/// One correction, as the places that decide proposals tell it.
pub(crate) struct Correction<'a> {
    pub(crate) at: &'a str,
    /// The proposal's id: a proposal is corrected once.
    pub(crate) id: &'a str,
    /// Where it was: a chat card or a comment.
    pub(crate) kind: &'a str,
    /// What it was about: a comment's label, or the card's document.
    pub(crate) label: &'a str,
    pub(crate) part: Option<&'a str>,
    /// The passage the proposal was about.
    pub(crate) quote: &'a str,
    /// What the team proposed.
    pub(crate) proposed: &'a str,
    /// Her own words, when she changed the proposal before accepting it.
    pub(crate) kept: Option<&'a str>,
    /// Why she rejected it, when she said.
    pub(crate) reason: Option<&'a str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Line<'a> {
    at: &'a str,
    id: &'a str,
    kind: &'a str,
    label: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    part: Option<&'a str>,
    quote: String,
    proposed: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    kept: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'a str>,
}

pub(crate) fn lines(work: &Directory) -> Vec<Value> {
    work.read(&Path::new(FOLDER).join(FILE))
        .ok()
        .map(|bytes| {
            String::from_utf8_lossy(&bytes)
                .lines()
                .filter_map(|line| serde_json::from_str(line).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Whether the decision teaches anything: she gave a reason, or kept words of her own.
pub(crate) fn teaches(correction: &Correction<'_>) -> bool {
    let said = |text: Option<&str>| text.is_some_and(|text| !text.trim().is_empty());
    said(correction.reason)
        || correction
            .kept
            .is_some_and(|text| !text.trim().is_empty() && text != correction.proposed)
}

/// Writes the correction down, unless it teaches nothing or that proposal already has its line. A
/// correction is a courtesy to her later turns: when it cannot be written, her decision stands.
pub(crate) fn keep(store: &mut Store, work: &Directory, correction: &Correction<'_>) {
    if !teaches(correction)
        || lines(work)
            .iter()
            .any(|line| line["id"].as_str() == Some(correction.id))
    {
        return;
    }
    let line = Line {
        at: correction.at,
        id: correction.id,
        kind: correction.kind,
        label: correction.label,
        part: correction.part,
        quote: kept(correction.quote),
        proposed: kept(correction.proposed),
        kept: correction
            .kept
            .filter(|text| *text != correction.proposed)
            .map(kept),
        reason: correction
            .reason
            .map(str::trim)
            .filter(|text| !text.is_empty()),
    };
    if let Ok(text) = serde_json::to_string(&line) {
        append(store, work, FILE, "", &format!("{text}\n"))
            .noted("agent", "correction-not-written");
    }
}
