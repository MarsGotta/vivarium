//! The notebook: what the author decided, what they revised and who knows what, kept apart from the roots
//! the text names. Both places are read, nothing moves on open, and the phrases an entry retired go on
//! being watched.

use std::fs;

use serde_json::{Value, json};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::reads;
use crate::notebook::NotebookEdit;
use crate::notebook::api::tests::decisions::{DECISION, snapshot, told, write};
use crate::story::who_knows::KnowsState;
use crate::team::api::tests::tool_server::{PART_1, PART_2, Run, Test, WORK, opened, text};

const NOTEBOOK_DECISION: &str = "notebook/decisions/ines-ya-no-espera.md";

fn entry(kind: &str, title: &str, day: &str, phrases: &[&str]) -> String {
    let list: String = phrases
        .iter()
        .map(|phrase| format!("  - {phrase}\n"))
        .collect();
    let phrases = if list.is_empty() {
        String::new()
    } else {
        format!("x-vivarium-retired-phrases:\n{list}")
    };
    format!(
        "---\ntype: {kind}\ntitle: {title}\nx-vivarium-date: \"{day}\"\n{phrases}---\n\nTexto de {title}.\n"
    )
}

fn ask(run: &Run, name: &str, arguments: Value) -> Result<Value, Box<dyn std::error::Error>> {
    let vivarium = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let answer = vivarium.try_tool(name, arguments.as_object().cloned().unwrap_or_default());
    let said = text(&answer);
    assert_ne!(answer.is_error, Some(true), "{name}: {said}");
    Ok(serde_json::from_str(&said)?)
}

#[test]
fn the_notebook_has_a_section_for_every_kind_the_work_keeps() -> Test {
    let run = opened()?;
    let notebook = run.engine.notebook(WORK)?;
    let kinds: Vec<&str> = notebook
        .sections
        .iter()
        .map(|section| section.kind.as_str())
        .collect();
    // Who knows what lives in the roots' own view; the notebook keeps what the author decided and revised.
    assert_eq!(kinds, ["decision", "revision", "note"]);
    assert!(
        notebook
            .sections
            .iter()
            .all(|section| section.label.is_none()),
        "the interface names the ones every work has"
    );
    Ok(())
}

#[test]
fn a_decision_kept_as_a_root_is_read_as_a_notebook_decision_and_stays_where_it_is() -> Test {
    let run = told()?;
    let before = snapshot(&run)?;
    let notebook = run.engine.notebook(WORK)?;
    let found = &notebook.sections[0].entries;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, DECISION);
    assert!(found[0].legacy);
    assert_eq!(found[0].title, "Nora espera sola");
    assert_eq!(found[0].date.as_deref(), Some("2026-12-10"));
    assert_eq!(
        found[0].decision.as_deref(),
        Some("Nora espera sola en el muelle.")
    );
    assert_eq!(
        found[0].replaces.as_deref(),
        Some("Iris esperaba con Nora.")
    );
    assert_eq!(
        found[0].phrases,
        ["Iris esperaba con Nora", "esperaban juntas"]
    );
    assert_eq!(found[0].state.as_deref(), Some("decidida"));
    assert_eq!(
        snapshot(&run)?,
        before,
        "reading the notebook moves and writes nothing"
    );
    Ok(())
}

#[test]
fn entries_come_newest_first_and_a_day_less_one_comes_last() -> Test {
    let run = opened()?;
    write(
        &run,
        "notebook/revisions/uno.md",
        &entry("Revision", "Uno", "2026-12-01", &[]),
    )?;
    write(
        &run,
        "notebook/revisions/dos.md",
        &entry("Revision", "Dos", "2026-12-11", &[]),
    )?;
    write(
        &run,
        "notebook/revisions/sin-dia.md",
        "---\ntype: Revision\ntitle: Sin día\n---\n",
    )?;
    let notebook = run.engine.notebook(WORK)?;
    let titles: Vec<&str> = notebook.sections[1]
        .entries
        .iter()
        .map(|entry| entry.title.as_str())
        .collect();
    assert_eq!(titles, ["Dos", "Uno", "Sin día"]);
    Ok(())
}

#[test]
fn a_new_revision_is_a_markdown_file_linked_to_its_part_and_written_through_the_store() -> Test {
    let run = opened()?;
    let made = run.engine.create_notebook_entry(
        WORK,
        "revision",
        "7 (II) rehecha por densidad",
        Some(PART_2),
    )?;
    assert_eq!(made.id, "notebook/revisions/7-ii-rehecha-por-densidad.md");
    assert_eq!(made.kind, "revision");
    assert_eq!(made.date.as_deref(), Some("2026-12-09"));
    assert_eq!(made.about.as_deref(), Some(PART_2));
    let file = fs::read_to_string(run.space.path().join(WORK).join(&made.id))?;
    assert!(file.starts_with("---\ntype: Revision\ntitle: "), "{file}");
    assert!(file.contains(&format!("x-vivarium-about: \"{PART_2}\"")));
    let again = run.engine.notebook(WORK)?;
    let seen = &again.sections[1].entries[0];
    assert!(
        seen.about_name
            .as_deref()
            .is_some_and(|name| !name.is_empty())
    );
    let second =
        run.engine
            .create_notebook_entry(WORK, "revision", "7 (II) rehecha por densidad", None)?;
    assert_eq!(
        second.id,
        "notebook/revisions/7-ii-rehecha-por-densidad-2.md"
    );
    assert!(
        run.engine
            .create_notebook_entry(WORK, "revision", "  ", None)
            .is_err()
    );
    assert!(
        run.engine
            .create_notebook_entry(WORK, "nada", "x", None)
            .is_err()
    );
    Ok(())
}

#[test]
fn saving_an_entry_changes_what_the_author_changed_and_keeps_the_rest() -> Test {
    let run = opened()?;
    write(
        &run,
        NOTEBOOK_DECISION,
        "---\ntype: Decision\ntitle: Ines ya no espera\nx-other: se queda\nx-vivarium-retired-phrases:\n  - Ines esperaba\nx-vivarium-state: decidida\n---\n\nPorque sí.\n",
    )?;
    let base = run.engine.notebook(WORK)?.sections[0].entries[0]
        .revision
        .clone();
    let saved = run.engine.save_notebook_entry(
        WORK,
        NOTEBOOK_DECISION,
        &base,
        &NotebookEdit {
            decision: Some("Ines espera en el faro".to_owned()),
            phrases: Some(vec!["Ines esperaba".to_owned(), "la verja".to_owned()]),
            state: Some("retirada".to_owned()),
            text: Some("Otra razón.".to_owned()),
            ..NotebookEdit::default()
        },
    )?;
    assert_eq!(saved.phrases, ["Ines esperaba", "la verja"]);
    assert!(saved.retired);
    assert_eq!(saved.text, "Otra razón.");
    let file = fs::read_to_string(run.space.path().join(WORK).join(NOTEBOOK_DECISION))?;
    assert!(file.contains("x-other: se queda"), "{file}");
    assert!(file.contains("x-vivarium-decision: \"Ines espera en el faro\""));
    let stale =
        run.engine
            .save_notebook_entry(WORK, NOTEBOOK_DECISION, &base, &NotebookEdit::default());
    assert!(
        matches!(stale, Err(EngineError::ExternalEditConflict)),
        "a stale base writes nothing"
    );
    let missing = run.engine.save_notebook_entry(
        WORK,
        "roots/characters/x.md",
        &base,
        &NotebookEdit::default(),
    );
    assert!(
        missing.is_err(),
        "only entries of the notebook are saved here"
    );
    Ok(())
}

#[test]
fn a_decision_kept_as_a_root_is_saved_where_it_is() -> Test {
    let run = told()?;
    let base = run.engine.notebook(WORK)?.sections[0].entries[0]
        .revision
        .clone();
    let saved = run.engine.save_notebook_entry(
        WORK,
        DECISION,
        &base,
        &NotebookEdit {
            replaces: Some("Iris y Nora esperaban".to_owned()),
            ..NotebookEdit::default()
        },
    )?;
    assert!(saved.legacy);
    assert_eq!(saved.replaces.as_deref(), Some("Iris y Nora esperaban"));
    assert!(run.space.path().join(WORK).join(DECISION).exists());
    Ok(())
}

#[test]
fn decisions_are_not_roots_the_list_the_counts_and_the_metrics_leave_them_out() -> Test {
    let run = told()?;
    write(
        &run,
        "index.md",
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n---\n",
    )?;
    write(
        &run,
        NOTEBOOK_DECISION,
        &entry(
            "Decision",
            "Ines ya no espera",
            "2026-12-11",
            &["Ines esperaba"],
        ),
    )?;
    run.engine.open_work(WORK)?;
    let catalogue = run.engine.list_roots(WORK)?;
    assert!(
        catalogue
            .roots
            .iter()
            .all(|root| root.type_id != "Decision")
    );
    assert!(catalogue.types.iter().all(|kind| kind.id != "Decision"));
    assert!(
        catalogue
            .roots
            .iter()
            .any(|root| root.id == "roots/characters/iris.md")
    );
    let metrics = run.engine.work_metrics(WORK, None)?;
    assert!(
        metrics
            .roots
            .iter()
            .all(|root| root.type_id != "Decision" && root.id != DECISION)
    );
    Ok(())
}

#[test]
fn comprobar_still_warns_about_a_phrase_of_a_notebook_decision_or_of_any_other_entry() -> Test {
    let run = told()?;
    write(
        &run,
        NOTEBOOK_DECISION,
        &entry(
            "Decision",
            "Ines ya no espera",
            "2026-12-11",
            &["sin decir nada"],
        ),
    )?;
    write(
        &run,
        "notebook/knowledge/aida.md",
        &entry(
            "Knowledge",
            "Aida no sabe",
            "2026-12-11",
            &["Iris esperaba con Nora"],
        ),
    )?;
    let found = run.engine.branch_retired(WORK, PART_2)?;
    let names: Vec<&str> = found
        .iter()
        .map(|finding| finding.decision_name.as_str())
        .collect();
    assert!(names.contains(&"Ines ya no espera"), "{names:?}");
    assert!(names.contains(&"Aida no sabe"), "{names:?}");
    assert!(
        names.contains(&"Nora espera sola"),
        "the root decision is still watched: {names:?}"
    );
    assert!(run.engine.branch_retired(WORK, PART_1)?.is_empty());
    let report = run.engine.decision_report(WORK, NOTEBOOK_DECISION)?;
    assert_eq!(report.decision.kind, "decision");
    assert!(report.places.iter().any(|place| place.id == PART_2));
    Ok(())
}

#[test]
fn a_retired_entry_is_no_longer_watched() -> Test {
    let run = told()?;
    write(
        &run,
        NOTEBOOK_DECISION,
        &entry(
            "Decision",
            "Ines ya no espera",
            "2026-12-11",
            &["sin decir nada"],
        )
        .replace("---\n\nTexto", "x-vivarium-state: retirada\n---\n\nTexto"),
    )?;
    let found = run.engine.branch_retired(WORK, PART_2)?;
    assert!(
        found
            .iter()
            .all(|finding| finding.decision_name != "Ines ya no espera")
    );
    Ok(())
}

#[test]
fn who_knows_is_computed_from_the_roots_that_declare_it() -> Test {
    let run = opened()?;
    write(
        &run,
        "roots/characters/nora.md",
        "---\ntype: Character\ntitle: Nora\n---\n",
    )?;
    write(
        &run,
        "roots/secrets/cartas.md",
        &format!(
            "---\ntype: Secret\ntitle: Las cartas\nx-vivarium-known-by:\n  - who: ../characters/nora.md\n    since: ../../{PART_1}\n---\n"
        ),
    )?;
    write(
        &run,
        "notebook/knowledge/vieja.md",
        &entry("Knowledge", "Vieja nota", "2026-12-01", &[]),
    )?;
    let notebook = run.engine.notebook(WORK)?;
    assert!(
        notebook
            .sections
            .iter()
            .all(|section| section.kind != "knowledge")
    );
    let table = run.engine.who_knows(WORK, Some(PART_1), true)?;
    assert_eq!(table.secrets.len(), 1);
    assert_eq!(table.secrets[0].id, "roots/secrets/cartas.md");
    let cell = &table.secrets[0].cells[0];
    assert_eq!(table.people[0].name, "Nora");
    assert_eq!(cell.state, KnowsState::Knows);
    assert_eq!(cell.since_id.as_deref(), Some(PART_1));
    assert_eq!(
        table.notes.len(),
        1,
        "the old note shows until the author removes it"
    );
    let catalogue = run.engine.list_roots(WORK)?;
    assert!(
        catalogue
            .roots
            .iter()
            .any(|root| root.id == "roots/secrets/cartas.md"),
        "the secret is still a root"
    );
    Ok(())
}

#[test]
fn read_notebook_answers_by_kind_and_refuses_one_the_work_does_not_have() -> Test {
    let run = told()?;
    write(
        &run,
        "notebook/revisions/uno.md",
        &entry("Revision", "Uno", "2026-12-01", &[]),
    )?;
    let all = ask(&run, "read_notebook", json!({}))?;
    let kinds: Vec<&str> = all["kinds"]
        .as_array()
        .map(|kinds| {
            kinds
                .iter()
                .filter_map(|kind| kind["kind"].as_str())
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(kinds, ["decision", "revision", "note", "knowledge"]);
    assert_eq!(all["kinds"][0]["entries"][0]["title"], "Nora espera sola");
    assert_eq!(
        all["kinds"][0]["entries"][0]["retiredPhrases"][0],
        "Iris esperaba con Nora"
    );
    let one = ask(&run, "read_notebook", json!({ "kind": "revision" }))?;
    assert_eq!(one["kinds"].as_array().map(Vec::len), Some(1));
    assert_eq!(one["kinds"][0]["entries"][0]["title"], "Uno");
    let vivarium = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let refused = vivarium.try_tool(
        "read_notebook",
        json!({ "kind": "nada" })
            .as_object()
            .cloned()
            .unwrap_or_default(),
    );
    assert_eq!(refused.is_error, Some(true));
    let decisions = ask(&run, "read_decisions", json!({}))?;
    assert!(
        decisions["plotDecisions"]
            .as_array()
            .is_some_and(|plot| !plot.is_empty()),
        "{decisions}"
    );
    Ok(())
}

#[test]
fn known_from_the_start_names_no_part_and_the_interface_says_it() -> Test {
    let run = opened()?;
    write(
        &run,
        "roots/characters/nora.md",
        "---\ntype: Character\ntitle: Nora\n---\n",
    )?;
    write(
        &run,
        "roots/secrets/trato.md",
        "---\ntype: Secret\ntitle: El trato\nx-vivarium-known-by:\n  - who: ../characters/nora.md\n    since: always\n---\n",
    )?;
    let table = run.engine.who_knows(WORK, None, false)?;
    let cell = &table.secrets[0].cells[0];
    assert_eq!(table.secrets[0].name, "El trato");
    assert_eq!(table.people[0].name, "Nora");
    assert_eq!(
        (cell.state, cell.since.as_deref()),
        (KnowsState::Knows, None),
        "«always» is the file's word for the start: it is never shown as a part"
    );
    Ok(())
}

#[test]
fn every_secret_is_in_who_knows_even_with_nobody_recorded() -> Test {
    let run = opened()?;
    // The kit says which types keep who knows them.
    write(
        &run,
        "index.md",
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n---\n",
    )?;
    write(
        &run,
        "roots/secrets/barca.md",
        "---\ntype: Secret\ntitle: La barca\n---\n",
    )?;
    let table = run.engine.who_knows(WORK, None, false)?;
    let barca = table
        .secrets
        .iter()
        .find(|secret| secret.name == "La barca");
    assert_eq!(
        barca.map(|secret| secret
            .cells
            .iter()
            .all(|cell| cell.state == KnowsState::Unaware)),
        Some(true),
        "a secret with nobody recorded is listed, so the author sees it is not noted"
    );
    Ok(())
}

#[test]
fn the_notebook_reads_each_root_once_and_the_old_notes_read_none() -> Test {
    let run = opened()?;
    write(
        &run,
        "roots/characters/nora.md",
        "---\ntype: Character\ntitle: Nora\n---\n",
    )?;
    for secret in ["cartas", "barca"] {
        write(
            &run,
            &format!("roots/secrets/{secret}.md"),
            &format!("---\ntype: Secret\ntitle: {secret}\n---\n"),
        )?;
    }
    write(
        &run,
        "notebook/knowledge/vieja.md",
        &entry("Knowledge", "Vieja nota", "2026-12-01", &[]),
    )?;
    let roots = fs::canonicalize(run.space.path())?.join(WORK).join("roots");

    let (notebook, listed) = reads::under(&roots, || run.engine.notebook(WORK));
    let (notes, asked) = reads::under(&roots, || run.engine.knowledge_view(WORK));

    assert_eq!(notebook?.sections.len(), 3);
    assert_eq!(notes?.len(), 1);
    let once = listed.iter().all(|(_, times)| *times == 1);
    assert!(listed.len() >= 3 && once, "{listed:?}");
    assert!(asked.is_empty(), "{asked:?}");
    Ok(())
}
