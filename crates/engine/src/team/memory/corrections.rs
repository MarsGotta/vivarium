//! The corrections the author makes to what the team proposes: a card or a comment she rejected with a
//! reason, or whose words she changed before accepting. Each one is a line of the work's
//! `.vivarium/agent/corrections.jsonl`, added through the store and never rewritten. At a natural close a
//! small run reads the ones no run has read yet and may propose a preference for her tray; once a run has
//! read a correction, a line says so and it is not sent again. Nothing here applies anything.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use serde_json::Value;

use crate::base::error::EngineError;
use crate::roots;
use crate::store::corrections::{FILE, lines};
use crate::store::outcomes::append;
use crate::store::{Directory, Store};
use crate::team::closing::{Group, Rejection};
use crate::writing::taken_back;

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
    let taken = taken_back::undone(work);
    for line in &all {
        let Some(id) = line["id"].as_str().filter(|id| !read.contains(id)) else {
            continue;
        };
        let kept_back = line["part"]
            .as_str()
            .is_some_and(|part| roots::kept_from_team(work, part));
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
    use crate::store::corrections::{Correction, keep};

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
