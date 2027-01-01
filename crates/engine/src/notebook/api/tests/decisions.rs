//! The plot decisions: how the work's files say them and where the scanner finds the version they
//! replaced, with the quote.

use std::fs;

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::base::{locks, reads};
use crate::kit;
use crate::kit::payload::TypeInfo;
use crate::notebook::decisions::DecisionProposal;
use crate::store::Directory;
use crate::store::decisions::CloseStatus;
use crate::store::layout::PlaceKind;
use crate::team::api::tests::tool_server::{PART_1, PART_2, Run, Test, WORK, opened};
use crate::team::assistants::Ran;
use crate::team::closing::CloseChange as Change;
use crate::team::payload::{CloseDecision, CloseKind};

pub(crate) const DECISION: &str = "roots/decisions/muelle.md";

pub(crate) fn write(run: &Run, relative: &str, source: &str) -> Test {
    let path = run.space.path().join(WORK).join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, source)?;
    Ok(())
}

pub(crate) fn decision(phrases: &[&str], state: &str) -> String {
    let list: String = phrases
        .iter()
        .map(|phrase| format!("  - {phrase}\n"))
        .collect();
    format!(
        "---\ntype: Decision\ntitle: Nora espera sola\nx-vivarium-decided-on: 2026-12-10\nx-vivarium-decided-by: Lena\nx-vivarium-decision: Nora espera sola en el muelle.\nx-vivarium-replaces: Iris esperaba con Nora.\nx-vivarium-retired-phrases:\n{list}x-vivarium-state: {state}\n---\n\nIris ya no espera.\n"
    )
}

/// A work whose draft part, plan, a root and the outline still tell the old version.
pub(crate) fn told() -> Result<Run, Box<dyn std::error::Error>> {
    let run = opened()?;
    write(
        &run,
        DECISION,
        &decision(&["Iris esperaba con Nora", "esperaban juntas"], "decidida"),
    )?;
    write(
        &run,
        "roots/characters/iris.md",
        "---\ntype: Character\ntitle: Iris\n---\n\nEn el muelle, Iris esperaba con Nora hasta que salía el ferry.\n",
    )?;
    write(
        &run,
        "outline.md",
        "---\ntype: Outline\n---\n\nLas dos esperaban juntas.\n\nEl faro se apaga.\n",
    )?;
    let part_2 = fs::read_to_string(run.space.path().join(WORK).join(PART_2))?;
    write(
        &run,
        PART_2,
        &format!("{part_2}\nIris esperaba con Nora, sin decir nada.\n"),
    )?;
    Ok(run)
}

#[test]
fn a_decision_lists_every_place_that_still_tells_the_old_version() -> Test {
    let run = told()?;
    let before = snapshot(&run)?;
    let report = run.engine.decision_report(WORK, DECISION)?;
    assert_eq!(report.decision.name, "Nora espera sola");
    assert_eq!(report.decision.decided_on.as_deref(), Some("2026-12-10"));
    assert_eq!(report.decision.decided_by.as_deref(), Some("Lena"));
    assert_eq!(report.decision.retired_phrases.len(), 2);
    let places: Vec<_> = report
        .places
        .iter()
        .map(|place| (place.kind, place.id.as_str()))
        .collect();
    assert_eq!(
        places,
        [
            (PlaceKind::Branch, PART_2),
            (PlaceKind::Document, "outline.md"),
            (PlaceKind::Root, "roots/characters/iris.md"),
        ]
    );
    let part = &report.places[0];
    assert!(!part.published);
    assert_eq!(
        part.hits[0].quote,
        "Iris esperaba con Nora, sin decir nada."
    );
    assert_eq!(part.hits[0].phrase, "Iris esperaba con Nora");
    assert_eq!(report.places[1].hits[0].quote, "Las dos esperaban juntas.");
    assert_eq!(snapshot(&run)?, before, "scanning changes no file");
    Ok(())
}

#[test]
fn what_was_retired_is_looked_for_reading_each_root_once() -> Test {
    let run = told()?;
    let roots = fs::canonicalize(run.space.path())?.join(WORK).join("roots");

    let (places, read) = reads::under(&roots, || run.engine.retired_everywhere(WORK));

    assert_eq!(places?.len(), 3);
    let once = read.iter().all(|(_, times)| *times == 1);
    assert!(read.len() >= 2 && once, "{read:?}");
    Ok(())
}

/// She renames a level of the work.
fn she_calls_the_chapters(run: &Run, label: &str) -> Test {
    let types = run.engine.open_work(WORK)?.types;
    let chapter = types.into_iter().find(|kind| kind.id == "chapter");
    let hers = TypeInfo {
        label: label.to_owned(),
        noun: label.to_lowercase(),
        ..chapter.ok_or("no chapter")?
    };
    run.engine.save_work_type(WORK, &hers)?;
    Ok(())
}

#[test]
fn the_places_are_called_what_the_tree_calls_them() -> Test {
    let run = told()?;
    she_calls_the_chapters(&run, "Jornada")?;
    let view = run.engine.where_we_are_view(WORK, 0, &|_| 0)?;
    let places = [
        run.engine.decision_report(WORK, DECISION)?.places,
        run.engine.retired_everywhere(WORK)?,
        vec![view.pending.decisions.ok_or("nothing to carry")?.place],
    ]
    .concat();
    three_changes(&run)?;
    let cards = run.engine.propagation(WORK, DECISION)?;
    let part = places.into_iter().filter(|place| place.id == PART_2);
    let card = cards.into_iter().filter(|card| card.target == PART_2);
    let names: Vec<_> = part
        .map(|place| place.name)
        .chain(card.filter_map(|card| card.title))
        .collect();
    assert_eq!(names, ["Episodio 3 › Jornada 1 › Parte (II)"; 4]);
    Ok(())
}

#[test]
fn the_decision_itself_and_a_retired_decision_are_not_places() -> Test {
    let run = told()?;
    let report = run.engine.decision_report(WORK, DECISION)?;
    assert!(report.places.iter().all(|place| place.id != DECISION));
    write(
        &run,
        DECISION,
        &decision(&["Iris esperaba con Nora"], "retirada"),
    )?;
    let report = run.engine.decision_report(WORK, DECISION)?;
    assert!(report.decision.retired);
    assert!(report.places.is_empty());
    assert!(run.engine.branch_retired(WORK, PART_2)?.is_empty());
    Ok(())
}

#[test]
fn comprobar_finds_the_old_version_in_the_part_with_its_decision() -> Test {
    let run = told()?;
    let found = run.engine.branch_retired(WORK, PART_2)?;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].decision_name, "Nora espera sola");
    assert_eq!(
        found[0].decision.as_deref(),
        Some("Nora espera sola en el muelle.")
    );
    assert_eq!(found[0].quote, "Iris esperaba con Nora, sin decir nada.");
    assert!(run.engine.branch_retired(WORK, PART_1)?.is_empty());
    Ok(())
}

#[test]
fn a_published_part_is_marked_as_published() -> Test {
    let run = told()?;
    write(
        &run,
        PART_1,
        "---\ntype: Branch\nx-vivarium-level: part\ntitle: Parte 1\nstatus: stable\nx-vivarium-order: 1\n---\n\nEsperaban juntas en la verja.\n",
    )?;
    let report = run.engine.decision_report(WORK, DECISION)?;
    let place = report
        .places
        .iter()
        .find(|place| place.id == PART_1)
        .ok_or("no place")?;
    assert!(place.published);
    Ok(())
}

#[test]
fn the_decisions_come_with_their_phrases_by_name() -> Test {
    let run = told()?;
    let all = run.engine.plot_decisions(WORK)?;
    assert_eq!(all.len(), 1);
    assert_eq!(
        all[0].retired_phrases,
        ["Iris esperaba con Nora", "esperaban juntas"]
    );
    Ok(())
}

pub(crate) type Snapshot = Vec<(String, Vec<u8>)>;

pub(crate) fn snapshot(run: &Run) -> Result<Snapshot, Box<dyn std::error::Error>> {
    fn walk(
        base: &std::path::Path,
        dir: &std::path::Path,
        out: &mut Snapshot,
    ) -> std::io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path
                .components()
                .any(|part| part.as_os_str() == ".vivarium" || part.as_os_str() == ".git")
            {
                continue;
            }
            if path.is_dir() {
                walk(base, &path, out)?;
            } else {
                out.push((
                    path.strip_prefix(base)
                        .unwrap_or(&path)
                        .display()
                        .to_string(),
                    fs::read(&path)?,
                ));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(run.space.path(), run.space.path(), &mut out)?;
    out.sort();
    Ok(out)
}

fn propose(run: &Run, path: &str, quote: &str, replacement: &str) -> Result<String, EngineError> {
    let work = Directory::open(&run.space.path().join(WORK)).map_err(EngineError::from)?;
    let config = kit::decisions(&run.engine.kit)
        .ok_or("no config")
        .map_err(|error| EngineError::Invalid(error.to_owned()))?;
    let write = run.engine.propagation_writer(&work, DECISION, config);
    write(
        &work,
        Change {
            path: path.to_owned(),
            quote: quote.to_owned(),
            replacement: replacement.to_owned(),
            note: None,
        },
    )
}

fn read(run: &Run, relative: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(
        run.space.path().join(WORK).join(relative),
    )?)
}

#[test]
fn a_change_for_a_place_waits_and_writes_nothing_until_the_author_accepts() -> Test {
    let run = told()?;
    let before = read(&run, PART_2)?;
    let id = propose(
        &run,
        PART_2,
        "Iris esperaba con Nora, sin decir nada.",
        "Nora esperaba sola, sin decir nada.",
    )?;
    let again = propose(
        &run,
        PART_2,
        "Iris esperaba con Nora, sin decir nada.",
        "Nora esperaba sola, sin decir nada.",
    )?;
    assert_eq!(id, again, "a retried request leaves one card");
    let kept = run.engine.propagation(WORK, DECISION)?;
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].status, CloseStatus::Pending);
    assert_eq!(kept[0].kind, CloseKind::Plan);
    assert_eq!(kept[0].note.as_deref(), Some("Iris esperaba con Nora"));
    assert_eq!(
        kept[0].title.as_deref(),
        Some("Episodio 3 › Capítulo 1 › Parte (II)")
    );
    assert_eq!(
        read(&run, PART_2)?,
        before,
        "a proposal does not touch the text"
    );
    Ok(())
}

/// The changes proposed for the draft part, the outline and the root of Iris.
fn three_changes(run: &Run) -> Result<(String, String, String), EngineError> {
    Ok((
        propose(
            run,
            PART_2,
            "Iris esperaba con Nora, sin decir nada.",
            "Nora esperaba sola, sin decir nada.",
        )?,
        propose(
            run,
            "outline.md",
            "Las dos esperaban juntas.",
            "Nora espera sola.",
        )?,
        propose(
            run,
            "roots/characters/iris.md",
            "En el muelle, Iris esperaba con Nora hasta que salía el ferry.",
            "En el muelle, Iris no espera: Nora se queda sola hasta que sale el ferry.",
        )?,
    ))
}

#[test]
fn accepting_changes_one_place_through_the_store_and_logs_the_decision() -> Test {
    let run = told()?;
    let root = read(&run, "roots/characters/iris.md")?;
    let (part, outline, character) = three_changes(&run)?;
    let decide = |id: &str, choice| run.engine.decide_propagation(WORK, DECISION, id, choice);
    decide(&part, CloseDecision::Accept { edited: None })?;
    only_the_part_changed(&run, &root)?;
    decide_the_rest(&run, &root, (&outline, &character))?;
    afterwards(&run)?;
    Ok(())
}

#[test]
fn the_page_of_a_root_is_told_of_the_change_accepted_in_it() -> Test {
    let run = told()?;
    let (_, _, character) = three_changes(&run)?;
    run.engine.open_root(WORK, "roots/characters/iris.md")?;
    let accept = CloseDecision::Accept { edited: None };
    run.engine
        .decide_propagation(WORK, DECISION, &character, accept)?;
    assert!(run.page_told());
    Ok(())
}

#[test]
fn a_proposal_that_does_not_help_is_refused() -> Test {
    let run = told()?;
    let quote = "Iris esperaba con Nora, sin decir nada.";
    assert!(
        propose(&run, PART_2, "Nora llegó.", "Otra cosa.").is_err(),
        "the quote does not tell the old version"
    );
    assert!(
        propose(&run, PART_2, quote, "Iris esperaba con Nora, callada.").is_err(),
        "the replacement still tells it"
    );
    assert!(
        propose(&run, PART_1, "La parte publicada.", "Otra.").is_err(),
        "that place does not tell it"
    );
    assert!(propose(&run, "../fuera.md", quote, "Nora espera.").is_err());
    assert!(
        propose(&run, DECISION, "Iris ya no espera.", "Nada.").is_err(),
        "the decision is not a place"
    );
    assert!(run.engine.propagation(WORK, DECISION)?.is_empty());
    Ok(())
}

fn ask(run: &Run, name: &str) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let vivarium = locks::lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let answer = vivarium.try_tool(name, serde_json::Map::new());
    assert_ne!(answer.is_error, Some(true));
    Ok(serde_json::from_str(
        &crate::team::api::tests::tool_server::text(&answer),
    )?)
}

#[test]
fn read_decisions_names_the_plot_decisions_and_their_retired_phrases() -> Test {
    let run = told()?;
    let before = snapshot(&run)?;
    let said = ask(&run, "read_decisions")?;
    let plot = said["plotDecisions"]
        .as_array()
        .ok_or("no plot decisions")?;
    assert_eq!(plot.len(), 1);
    assert_eq!(plot[0]["name"], "Nora espera sola");
    assert_eq!(plot[0]["decidedBy"], "Lena");
    assert_eq!(plot[0]["decision"], "Nora espera sola en el muelle.");
    assert_eq!(plot[0]["replaces"], "Iris esperaba con Nora.");
    assert_eq!(plot[0]["state"], "decided");
    assert_eq!(plot[0]["stillToldIn"], 3);
    assert_eq!(
        plot[0]["places"][0]["sentences"][0],
        "Iris esperaba con Nora, sin decir nada."
    );
    assert_eq!(
        said["retiredPhrases"],
        serde_json::json!(["Iris esperaba con Nora", "esperaban juntas"])
    );
    let state = ask(&run, "read_story_state")?;
    assert_eq!(state["decisionsNotPropagated"][0]["places"], 3);
    assert_eq!(snapshot(&run)?, before, "reading writes no file");
    Ok(())
}

/// What a run that proposes the changes is told, with its places.
fn told_to_the_run(run: &Run) -> Result<String, Box<dyn std::error::Error>> {
    let (_, _, report, _) = run
        .engine
        .ready(&locks::lock(&run.engine.server), WORK, DECISION)?;
    Ok(crate::team::api::propagation::prompt(&report))
}

#[test]
fn a_root_kept_from_the_team_is_no_place_of_the_run_that_proposes_the_changes() -> Test {
    let run = told()?;
    assert!(told_to_the_run(&run)?.contains("hasta que salía el ferry"));
    write(
        &run,
        "roots/characters/iris.md",
        "---\ntype: Character\ntitle: Iris\nx-vivarium-context: never\n---\n\nEn el muelle, Iris esperaba con Nora hasta que salía el ferry.\n",
    )?;
    let prompt = told_to_the_run(&run)?;
    assert!(!prompt.contains("hasta que salía el ferry"), "{prompt}");
    assert!(prompt.contains("sin decir nada"), "{prompt}");
    let refused = |place: &str| {
        let quote = "En el muelle, Iris esperaba con Nora hasta que salía el ferry.";
        let answer = propose(&run, place, quote, "En el muelle, Nora esperaba sola.");
        answer.err().map(|error| error.to_string())
    };
    let kept_back = refused("roots/characters/iris.md");
    assert!(kept_back.is_some());
    assert_eq!(
        kept_back,
        refused("roots/characters/nobody.md"),
        "as if it were not there"
    );
    let report = run.engine.decision_report(WORK, DECISION)?;
    assert_eq!(report.places.len(), 3, "she still sees every place");
    Ok(())
}

/// The work is read once for all of them: each decision is still told only in its own places.
#[test]
fn several_decisions_keep_each_its_own_places() -> Test {
    let run = told()?;
    let other = decision(&["esperaban juntas", "El faro se apaga"], "decidida");
    write(&run, "roots/decisions/faro.md", &other)?;
    write(
        &run,
        "roots/decisions/vieja.md",
        &decision(&["Iris esperaba con Nora"], "retirada"),
    )?;
    let said = ask(&run, "read_decisions")?;
    let plot = said["plotDecisions"].as_array().ok_or("no decisions")?;
    assert_eq!(plot.len(), 3);
    for told in plot {
        let id = told["id"].as_str().ok_or("no id")?;
        let places = run.engine.decision_report(WORK, id)?.places;
        assert_eq!(told["stillToldIn"], places.len(), "{id}");
        let named: Vec<_> = places.iter().map(|place| place.id.as_str()).collect();
        let listed: Vec<_> = told["places"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|place| place["id"].as_str())
            .collect();
        assert_eq!(listed, named, "{id}");
    }
    Ok(())
}

#[test]
fn a_retired_decision_adds_no_phrase_to_avoid() -> Test {
    let run = told()?;
    write(
        &run,
        DECISION,
        &decision(&["Iris esperaba con Nora"], "retirada"),
    )?;
    let said = ask(&run, "read_decisions")?;
    assert_eq!(said["plotDecisions"][0]["state"], "retired");
    assert_eq!(said["retiredPhrases"], serde_json::json!([]));
    assert_eq!(said["plotDecisions"][0]["stillToldIn"], 0);
    Ok(())
}

#[test]
fn ids_that_are_not_the_works_own_are_refused() -> Test {
    let run = told()?;
    let before = snapshot(&run)?;
    for bad in [
        "../fuera.md",
        "/etc/passwd",
        "roots/../../x.md",
        "roots/characters/iris.md",
        "branches/../index.md",
    ] {
        assert!(
            run.engine.decision_report(WORK, bad).is_err(),
            "report {bad}"
        );
        assert!(
            run.engine.propagation(WORK, bad).is_err(),
            "propagation {bad}"
        );
        assert!(run.engine.run_propagation(WORK, bad).is_err(), "run {bad}");
        assert!(
            run.engine
                .decide_propagation(WORK, bad, "x", CloseDecision::Reject { reason: None })
                .is_err(),
            "decide {bad}"
        );
        assert!(
            run.engine.branch_retired(WORK, bad).is_err(),
            "branch {bad}"
        );
    }
    assert_eq!(snapshot(&run)?, before);
    assert!(!run.space.path().join("fuera.md").exists());
    Ok(())
}

#[test]
fn a_decision_the_close_proposes_becomes_a_notebook_entry_only_when_the_author_accepts() -> Test {
    use crate::team::closing::Record;
    let run = opened_plain()?;
    write(
        &run,
        "index.md",
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n---\n",
    )?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    let write =
        run.engine
            .close_decision_writer(&work, PART_1.to_owned(), Ran::chosen(Model::Claude));
    let proposal = barca;
    assert!(
        write(&work, proposal(vec![])).is_err(),
        "no phrase, no decision"
    );
    let id = write(&work, proposal(vec!["la barca a flote"]))?;
    let path = run
        .space
        .path()
        .join(WORK)
        .join("notebook/decisions/la-barca-se-hunde.md");
    assert!(!path.exists(), "a proposal writes nothing");
    let mut state = run.engine.state();
    let mut record = Record::read(&work, PART_1)?;
    record.decide(
        &mut state.store,
        &work,
        PART_1,
        &id,
        CloseDecision::Accept { edited: None },
        "2026-12-12T10:00:00Z".to_owned(),
    )?;
    drop(state);
    let made = fs::read_to_string(&path)?;
    assert!(
        made.contains("type: Decision") || made.contains("type: \"Decision\""),
        "{made}"
    );
    assert!(made.contains("la barca a flote"));
    assert!(
        made.contains("verified"),
        "the author's acceptance is marked"
    );
    assert_eq!(run.engine.plot_decisions(WORK)?.len(), 1);
    Ok(())
}

fn opened_plain() -> Result<Run, Box<dyn std::error::Error>> {
    opened()
}

fn barca(phrases: Vec<&str>) -> DecisionProposal {
    DecisionProposal {
        title: "La barca se hunde".to_owned(),
        decision: "La barca se hunde en el episodio 2.".to_owned(),
        replaces: "La barca seguía a flote.".to_owned(),
        retired_phrases: phrases.into_iter().map(str::to_owned).collect(),
        why: Some("Lo decidió la autora.".to_owned()),
    }
}

/// What the record and the log say once two changes were accepted and one rejected.
fn afterwards(run: &Run) -> Test {
    let states: Vec<_> = run
        .engine
        .propagation(WORK, DECISION)?
        .iter()
        .map(|item| item.status)
        .collect();
    assert_eq!(
        states,
        [
            CloseStatus::Accepted,
            CloseStatus::Accepted,
            CloseStatus::Rejected
        ]
    );
    let journal = read(run, ".vivarium/decisions.jsonl")?;
    assert_eq!(journal.matches("acceptClose").count(), 2);
    assert_eq!(journal.matches("rejectClose").count(), 1);
    let left = run.engine.decision_report(WORK, DECISION)?;
    let ids: Vec<_> = left.places.iter().map(|place| place.id.as_str()).collect();
    assert!(!ids.contains(&PART_2) && !ids.contains(&"outline.md"));
    Ok(())
}

/// After the part was accepted: its text changed, and the outline and the root wait as they were.
fn only_the_part_changed(run: &Run, root: &str) -> Test {
    assert!(read(run, PART_2)?.contains("\nNora esperaba sola, sin decir nada.\n"));
    assert!(!read(run, PART_2)?.contains("Iris esperaba con Nora"));
    assert_eq!(
        read(run, "outline.md")?
            .matches("Las dos esperaban juntas.")
            .count(),
        1,
        "the other places wait"
    );
    assert_eq!(read(run, "roots/characters/iris.md")?, root);
    Ok(())
}

/// The author edits and accepts the outline's change and rejects the root's.
fn decide_the_rest(run: &Run, root: &str, (outline, character): (&str, &str)) -> Test {
    let decide = |id: &str, choice| run.engine.decide_propagation(WORK, DECISION, id, choice);
    decide(
        outline,
        CloseDecision::Accept {
            edited: Some("Nora espera sola, de noche.".to_owned()),
        },
    )?;
    assert!(read(run, "outline.md")?.contains("Nora espera sola, de noche."));
    decide(
        character,
        CloseDecision::Reject {
            reason: Some("lo cuento yo".to_owned()),
        },
    )?;
    assert_eq!(
        read(run, "roots/characters/iris.md")?,
        root,
        "a rejection changes nothing"
    );
    Ok(())
}
