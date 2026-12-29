//! The corrections the author makes to what the team proposes: a card or a comment she rejected with a
//! reason, or whose words she changed before accepting. Each one is a line of the work's
//! `.vivarium/agent/corrections.jsonl`, added through the store and never rewritten. At a natural close a
//! small run reads the ones no run has read yet and may propose a preference for her tray; once a run has
//! read a correction, a line says so and it is not sent again. Nothing here applies anything.

use crate::trouble_log::Heeded;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use super::closing::{Group, Rejection};
use super::layers::FOLDER;
use super::records::{append, kept};
use crate::error::EngineError;
use crate::store::{Directory, Store};

const FILE: &str = "corrections.jsonl";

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
struct Line<'a> {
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

fn lines(work: &Directory) -> Vec<Value> {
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
fn teaches(correction: &Correction<'_>) -> bool {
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

/// The corrections no run has read yet, by label, with the ids they came from.
pub(crate) fn waiting(work: &Directory) -> (Vec<Group>, Vec<String>) {
    let all = lines(work);
    let read: BTreeSet<&str> = all
        .iter()
        .filter_map(|line| line["considered"].as_array())
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let mut by_label: BTreeMap<String, Vec<Rejection>> = BTreeMap::new();
    let mut ids = Vec::new();
    // Words she kept and then took back are no preference of hers.
    let taken = crate::taken_back::undone(work);
    for line in &all {
        let Some(id) = line["id"].as_str().filter(|id| !read.contains(id)) else {
            continue;
        };
        let kept_back = line["part"]
            .as_str()
            .is_some_and(|part| crate::roots::kept_from_team(work, part));
        if kept_back || (line["kept"].is_string() && taken.contains(id)) {
            continue;
        }
        let text = |key: &str| line[key].as_str().map(str::to_owned);
        let label = text("label")
            .filter(|label| !label.is_empty())
            .unwrap_or_else(|| line["kind"].as_str().unwrap_or("chat").to_owned());
        by_label.entry(label).or_default().push(Rejection {
            quote: text("quote").unwrap_or_default(),
            proposed: text("proposed").unwrap_or_default(),
            reason: text("reason"),
            kept: text("kept"),
        });
        ids.push(id.to_owned());
    }
    let groups = by_label
        .into_iter()
        .map(|(label, rejected)| Group { label, rejected })
        .collect();
    (groups, ids)
}

/// Writes down that a run has read these corrections, so no later run is sent them again.
///
/// # Errors
/// If the line cannot be added.
pub(crate) fn considered(
    store: &mut Store,
    work: &Directory,
    ids: &[String],
    at: &str,
) -> Result<(), EngineError> {
    if ids.is_empty() {
        return Ok(());
    }
    let line = serde_json::json!({ "at": at, "considered": ids });
    let text = serde_json::to_string(&line).map_err(io::Error::other)?;
    append(store, work, FILE, "", &format!("{text}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn correction<'a>(
        id: &'a str,
        reason: Option<&'a str>,
        kept: Option<&'a str>,
    ) -> Correction<'a> {
        Correction {
            at: "2026-12-19T10:00:00Z",
            id,
            kind: "chat",
            label: "Escaleta",
            part: None,
            quote: "La salida es hoy.",
            proposed: "La salida es mañana.",
            kept,
            reason,
        }
    }

    #[test]
    fn a_correction_is_kept_once_and_a_bare_decision_is_not_kept()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let work = Directory::open(folder.path())?;
        let mut store = Store::default();
        keep(&mut store, &work, &correction("a", None, None));
        keep(
            &mut store,
            &work,
            &correction("b", None, Some("La salida es mañana.")),
        );
        keep(
            &mut store,
            &work,
            &correction("c", Some("Prefiero no adelantar nada"), None),
        );
        keep(&mut store, &work, &correction("c", Some("Otra vez"), None));
        keep(
            &mut store,
            &work,
            &correction("d", None, Some("La salida es el lunes.")),
        );
        let (groups, ids) = waiting(&work);
        assert_eq!(ids, ["c", "d"]);
        assert_eq!(groups.len(), 1);
        assert_eq!(
            groups[0].rejected[0].reason.as_deref(),
            Some("Prefiero no adelantar nada")
        );
        assert_eq!(
            groups[0].rejected[1].kept.as_deref(),
            Some("La salida es el lunes.")
        );
        Ok(())
    }

    #[test]
    fn a_correction_a_run_has_read_is_not_sent_again() -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let work = Directory::open(folder.path())?;
        let mut store = Store::default();
        keep(&mut store, &work, &correction("c", Some("No"), None));
        let (_, ids) = waiting(&work);
        considered(&mut store, &work, &ids, "2026-12-19T11:00:00Z")?;
        assert!(waiting(&work).1.is_empty());
        keep(&mut store, &work, &correction("e", Some("Tampoco"), None));
        assert_eq!(waiting(&work).1, ["e"]);
        let file =
            std::fs::read_to_string(folder.path().join(".vivarium/agent/corrections.jsonl"))?;
        assert_eq!(file.lines().count(), 3, "the file only ever grows");
        Ok(())
    }

    #[test]
    fn words_of_a_root_kept_from_the_team_are_not_sent() -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let work = Directory::open(folder.path())?;
        let mut store = Store::default();
        std::fs::create_dir_all(folder.path().join("roots"))?;
        for (name, line) in [("nora", ""), ("theo", "x-vivarium-context: never\n")] {
            let id = format!("roots/{name}.md");
            std::fs::write(
                folder.path().join(&id),
                format!("---\ntype: Character\ntitle: {name}\n{line}---\n"),
            )?;
            let made = Correction {
                part: Some(&id),
                ..correction(name, Some("No es así"), None)
            };
            keep(&mut store, &work, &made);
        }
        assert_eq!(waiting(&work).1, ["nora"]);
        // What she said of a root stays kept back when another one that may go takes its place.
        let replaced = "---\ntype: Character\ntitle: Theo\nstatus: deprecated\nsuperseded_by: nora.md\nx-vivarium-context: never\n---\n";
        std::fs::write(folder.path().join("roots/theo.md"), replaced)?;
        assert_eq!(waiting(&work).1, ["nora"]);
        Ok(())
    }
}
