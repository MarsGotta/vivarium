//! «Preparar para la vista» on a real author space: what a run reads, what the engine keeps of what
//! the AI proposes and what it refuses (never shown), and what accepting, setting aside and a document
//! that moved since it was read do. The AI is played through the run's own MCP tools, as the fake
//! Claude Code of the journeys plays it.

use std::fs;

use serde_json::{Value, json};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::store::{self, Directory};
use crate::team::api::room::Lane;
use crate::team::api::tests::tool_server::{Run, Test, WORK, started, text};
use crate::team::proposals::{self, Held, ParagraphChange, ProposalKind, ViewDocument};
use crate::team::runs::MonitoredRun;
use crate::team::tools::Vivarium;

const FRONT: &str = "---\ntype: Zeed\nx-other: «se queda»\n---\n";
const HEADING: &str = "# Semilla";
const FIRST: &str = "La marea manda en el pueblo. Nadie sale cuando sube.";
const SECOND: &str = "Nora se queda en el puerto hasta el final.";
const LIST: &str = "- Iris: teme quedarse sola.\n- Theo: calla lo que sabe.";
const MARKED: &str = "**Ya marcado** (decidido). Este no hace falta.";

fn zeed() -> String {
    format!("{FRONT}\n{HEADING}\n\n{FIRST}\n\n{SECOND}\n\n{LIST}\n\n{MARKED}\n")
}

fn seed() -> ViewDocument {
    ViewDocument::Work {
        work_id: WORK.to_owned(),
        id: "zeed.md".to_owned(),
    }
}

/// A space whose work keeps the seed document above.
fn with_seed() -> Result<Run, Box<dyn std::error::Error>> {
    let run = started()?;
    fs::write(run.space.path().join(WORK).join("zeed.md"), zeed())?;
    Ok(run)
}

fn on_disk(run: &Run) -> Result<String, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(
        run.space.path().join(WORK).join("zeed.md"),
    )?)
}

fn call(server: &Vivarium, name: &str, arguments: &Value) -> (bool, String) {
    let answer = server.try_tool(name, arguments.as_object().cloned().unwrap_or_default());
    (answer.is_error != Some(true), text(&answer))
}

/// What read_paragraphs gives from the top: the revision and the blocks.
fn read(server: &Vivarium) -> Result<Value, Box<dyn std::error::Error>> {
    let (ok, said) = call(server, "read_paragraphs", &json!({}));
    assert!(ok, "{said}");
    Ok(serde_json::from_str(&said)?)
}

fn propose(server: &Vivarium, block: u32, revision: &str, text: &str) -> (bool, String) {
    call(
        server,
        "propose_marks",
        &json!({ "block": block, "revision": revision, "text": text }),
    )
}

#[test]
fn prepare_view_1_a_reading_counts_the_paragraphs_and_lists_with_no_mark() -> Test {
    let run = with_seed()?;
    assert_eq!(run.engine.view_marks_reading(&seed())?.unmarked, 3);
    Ok(())
}

#[test]
fn prepare_view_2_the_run_reads_each_block_with_its_place_and_the_revision() -> Test {
    let run = with_seed()?;
    let (server, _) = run.engine.view_marks_server(&seed())?;
    assert_eq!(
        server.offered(),
        vec![
            ("read_paragraphs".to_owned(), true),
            ("propose_marks".to_owned(), false),
            ("read_more".to_owned(), true)
        ],
        "one read and one proposal, nothing that writes"
    );
    let page = read(&server)?;
    assert_eq!(page["revision"], store::hash(zeed().as_bytes()));
    assert_eq!(page["next"], Value::Null);
    let blocks: Vec<(u64, String, String, bool)> = page["blocks"]
        .as_array()
        .ok_or("blocks")?
        .iter()
        .map(|block| {
            (
                block["block"].as_u64().unwrap_or(99),
                block["kind"].as_str().unwrap_or_default().to_owned(),
                block["text"].as_str().unwrap_or_default().to_owned(),
                block["marked"].as_bool().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        blocks,
        vec![
            (0, "heading".to_owned(), HEADING.to_owned(), false),
            (1, "paragraph".to_owned(), FIRST.to_owned(), false),
            (2, "paragraph".to_owned(), SECOND.to_owned(), false),
            (3, "list".to_owned(), LIST.to_owned(), false),
            (4, "paragraph".to_owned(), MARKED.to_owned(), true),
        ]
    );
    Ok(())
}

#[test]
fn prepare_view_3_only_proposals_that_add_marks_are_kept_and_the_refused_are_never_shown() -> Test {
    let run = with_seed()?;
    let (server, tally) = run.engine.view_marks_server(&seed())?;
    let revision = store::hash(zeed().as_bytes());
    let bold = "**La marea manda en el pueblo**. Nadie sale cuando sube.";
    let marker = "Nora se queda en el puerto hasta el final (se guarda para el final).";
    let list = "- **Iris**: teme quedarse sola.\n- **Theo**: calla lo que sabe.";
    for (block, proposed) in [(1, bold), (2, marker), (3, list)] {
        let (ok, said) = propose(&server, block, &revision, proposed);
        assert!(ok, "{block}: {said}");
    }
    let changed_word = "**La marea manda en el puerto**. Nadie sale cuando sube.";
    let (ok, said) = propose(&server, 1, &revision, changed_word);
    assert!(!ok && said.contains("more than the marks"), "{said}");
    let (ok, said) = propose(&server, 0, &revision, "# **Semilla**");
    assert!(!ok && said.contains("not a paragraph"), "{said}");
    let (ok, said) = propose(&server, 2, "an-old-revision", marker);
    assert!(!ok && said.contains("read it again"), "{said}");
    let shown = run.engine.paragraph_proposals(&seed())?;
    let texts: Vec<(u32, &str, &str, bool)> = shown
        .iter()
        .map(|found| {
            (
                found.block,
                found.before.as_str(),
                found.text.as_str(),
                found.stale,
            )
        })
        .collect();
    assert_eq!(
        texts,
        vec![
            (1, FIRST, bold, false),
            (2, SECOND, marker, false),
            (3, LIST, list, false)
        ]
    );
    assert!(
        !shown
            .iter()
            .any(|found| found.text.contains("en el puerto**"))
    );
    assert_eq!((tally.proposed(), tally.refused()), (3, 3));
    assert_eq!(on_disk(&run)?, zeed(), "a proposal writes nothing of hers");
    Ok(())
}

const BOLD: &str = "**La marea manda en el pueblo** (decidido). Nadie sale cuando sube.";
const LIST_MARKED: &str = "- **Iris**: teme quedarse sola.\n- **Theo**: calla lo que sabe.";

/// The seed open in the editor, with proposals queued for its first paragraph and its list.
fn with_two_proposals() -> Result<Run, Box<dyn std::error::Error>> {
    let run = with_seed()?;
    run.open_work()?;
    run.engine.open_branch(WORK, "zeed.md")?;
    let (server, _) = run.engine.view_marks_server(&seed())?;
    let revision = store::hash(zeed().as_bytes());
    assert!(propose(&server, 1, &revision, BOLD).0);
    assert!(propose(&server, 3, &revision, LIST_MARKED).0);
    Ok(run)
}

/// Accepts the first proposal waiting, in the order of the blocks.
fn accept_first(run: &Run) -> Test {
    let first = run.engine.paragraph_proposals(&seed())?[0].id.clone();
    run.engine.accept_paragraph_proposal(&seed(), &first)?;
    Ok(())
}

#[test]
fn prepare_view_4_accepting_one_changes_only_its_paragraph_and_the_rest_stay_current() -> Test {
    let run = with_two_proposals()?;
    accept_first(&run)?;
    assert_eq!(
        on_disk(&run)?,
        zeed().replacen(FIRST, BOLD, 1),
        "every byte outside the paragraph is as it was"
    );
    let left = run.engine.paragraph_proposals(&seed())?;
    assert_eq!(left.len(), 1);
    assert!(
        !left[0].stale,
        "accepting one does not put the others out of date"
    );
    accept_first(&run)?;
    assert_eq!(
        on_disk(&run)?,
        zeed()
            .replacen(FIRST, BOLD, 1)
            .replacen(LIST, LIST_MARKED, 1)
    );
    Ok(())
}

#[test]
fn prepare_view_4_each_acceptance_is_logged_and_the_editor_reads_the_saved_text() -> Test {
    let run = with_two_proposals()?;
    accept_first(&run)?;
    accept_first(&run)?;
    assert!(run.engine.paragraph_proposals(&seed())?.is_empty());
    let log = fs::read_to_string(
        run.space
            .path()
            .join(WORK)
            .join(".vivarium/decisions.jsonl"),
    )?;
    assert_eq!(
        log.matches("\"kind\":\"acceptParagraph\"").count(),
        2,
        "{log}"
    );
    let view = run.engine.open_branch(WORK, "zeed.md")?;
    assert_eq!(view.blocks.len(), 5);
    Ok(())
}

#[test]
fn prepare_view_4_a_paragraph_added_after_a_block_moves_the_proposals_below_it() -> Test {
    let run = with_seed()?;
    let revision = store::hash(zeed().as_bytes());
    let home = Directory::open(&run.space.path().join(WORK))?;
    let held = |id: &str, block: u32, change, before: &str, text: &str| Held {
        id: id.to_owned(),
        file: "zeed.md".to_owned(),
        block,
        revision: revision.clone(),
        kind: ProposalKind::Marks,
        change,
        before: before.to_owned(),
        text: text.to_owned(),
    };
    let example = held(
        "example",
        1,
        ParagraphChange::InsertAfter,
        FIRST,
        "Una frase de muestra.",
    );
    let below = held("below", 3, ParagraphChange::Replace, LIST, LIST_MARKED);
    for one in [example, below] {
        proposals::keep(&mut run.engine.state().store, &home, one)?;
    }
    run.engine.accept_paragraph_proposal(&seed(), "example")?;
    assert_eq!(
        on_disk(&run)?,
        zeed().replacen(FIRST, &format!("{FIRST}\n\nUna frase de muestra."), 1)
    );
    let moved = run.engine.paragraph_proposals(&seed())?;
    assert_eq!((moved[0].block, moved[0].stale), (4, false));
    run.engine.accept_paragraph_proposal(&seed(), "below")?;
    assert!(on_disk(&run)?.contains(LIST_MARKED));
    Ok(())
}

#[test]
fn prepare_view_5_a_proposal_for_a_document_that_moved_cannot_be_applied() -> Test {
    let run = with_seed()?;
    let (server, _) = run.engine.view_marks_server(&seed())?;
    let revision = store::hash(zeed().as_bytes());
    let bold = "**La marea manda en el pueblo**. Nadie sale cuando sube.";
    assert!(propose(&server, 1, &revision, bold).0);
    let moved = format!("{}Una línea nueva.\n", zeed());
    fs::write(run.space.path().join(WORK).join("zeed.md"), &moved)?;
    let shown = run.engine.paragraph_proposals(&seed())?;
    assert!(shown[0].stale, "it says it is out of date");
    assert!(matches!(
        run.engine.accept_paragraph_proposal(&seed(), &shown[0].id),
        Err(EngineError::StaleComment)
    ));
    assert_eq!(on_disk(&run)?, moved, "nothing was written");
    Ok(())
}

#[test]
fn prepare_view_6_a_proposal_set_aside_is_not_offered_again_for_the_same_text() -> Test {
    let run = with_seed()?;
    let (server, tally) = run.engine.view_marks_server(&seed())?;
    let revision = store::hash(zeed().as_bytes());
    let marker = "Nora se queda en el puerto hasta el final (decidido).";
    assert!(propose(&server, 2, &revision, marker).0);
    let id = run.engine.paragraph_proposals(&seed())?[0].id.clone();
    run.engine.dismiss_paragraph_proposal(&seed(), &id)?;
    assert!(run.engine.paragraph_proposals(&seed())?.is_empty());
    assert_eq!(on_disk(&run)?, zeed());
    let (ok, said) = propose(&server, 2, &revision, marker);
    assert!(ok && said.contains("dropped"), "{said}");
    assert!(run.engine.paragraph_proposals(&seed())?.is_empty());
    assert_eq!((tally.proposed(), tally.refused()), (1, 0));
    let log = fs::read_to_string(
        run.space
            .path()
            .join(WORK)
            .join(".vivarium/decisions.jsonl"),
    )?;
    assert!(log.contains("\"kind\":\"rejectParagraph\""), "{log}");
    Ok(())
}

#[test]
fn a_card_that_cannot_be_applied_is_set_aside_without_silencing_the_same_marks() -> Test {
    let run = with_seed()?;
    let (server, _) = run.engine.view_marks_server(&seed())?;
    let marker = "Nora se queda en el puerto hasta el final (decidido).";
    assert!(propose(&server, 2, &store::hash(zeed().as_bytes()), marker).0);
    let moved = format!("{}\nUna línea nueva.\n", zeed());
    fs::write(run.space.path().join(WORK).join("zeed.md"), &moved)?;
    let stale = run.engine.paragraph_proposals(&seed())?;
    assert!(stale[0].stale);
    run.engine
        .dismiss_paragraph_proposal(&seed(), &stale[0].id)?;
    assert!(run.engine.paragraph_proposals(&seed())?.is_empty());

    let (ok, said) = propose(&server, 2, &store::hash(moved.as_bytes()), marker);
    assert!(ok && !said.contains("dropped"), "{said}");
    let waiting = run.engine.paragraph_proposals(&seed())?;
    assert_eq!(waiting.len(), 1);
    assert!(!waiting[0].stale);
    Ok(())
}

const GUIDE: &str =
    "# Guía de práctica\n\nSubtexto en el diálogo: dicen una cosa y quieren otra.\n";

/// A space with a practice guide, and where its file is.
fn with_guide() -> Result<(Run, std::path::PathBuf), Box<dyn std::error::Error>> {
    let run = started()?;
    let guide = run.space.path().join("practice/narrative-guide.md");
    fs::create_dir_all(run.space.path().join("practice"))?;
    fs::write(&guide, GUIDE)?;
    Ok((run, guide))
}

#[test]
fn prepare_view_7_the_practice_guide_of_the_space_takes_its_marks_the_same_way() -> Test {
    let (run, guide) = with_guide()?;
    let document = ViewDocument::PracticeGuide;
    assert_eq!(run.engine.view_marks_reading(&document)?.unmarked, 1);
    let (server, _) = run.engine.view_marks_server(&document)?;
    let revision = store::hash(GUIDE.as_bytes());
    assert_eq!(read(&server)?["revision"], revision.as_str());
    let bold = "**Subtexto en el diálogo**: dicen una cosa y quieren otra.";
    assert!(propose(&server, 1, &revision, bold).0);
    accept_first_of(&run, &document)?;
    assert_eq!(
        fs::read_to_string(&guide)?,
        GUIDE.replacen("Subtexto en el diálogo", "**Subtexto en el diálogo**", 1)
    );
    Ok(())
}

fn accept_first_of(run: &Run, document: &ViewDocument) -> Test {
    let first = run.engine.paragraph_proposals(document)?[0].id.clone();
    run.engine.accept_paragraph_proposal(document, &first)?;
    Ok(())
}

#[test]
fn prepare_view_8_only_the_works_documents_and_the_practice_guide_are_read() -> Test {
    let run = with_seed()?;
    for id in [
        "../zeed.md",
        "branches/ep3-harvest-festival/ch-05-iris/part-2.md",
        "index.md",
        ".vivarium/paragraph-proposals.json",
        "/etc/passwd",
        "",
    ] {
        let document = ViewDocument::Work {
            work_id: WORK.to_owned(),
            id: id.to_owned(),
        };
        assert!(run.engine.view_marks_reading(&document).is_err(), "{id}");
        assert!(run.engine.run_view_marks(&document).is_err(), "{id}");
        assert!(run.engine.paragraph_proposals(&document).is_err(), "{id}");
    }
    let elsewhere = ViewDocument::Work {
        work_id: "../tidewater".to_owned(),
        id: "zeed.md".to_owned(),
    };
    assert!(run.engine.view_marks_reading(&elsewhere).is_err());
    let missing = ViewDocument::Work {
        work_id: WORK.to_owned(),
        id: "tone.md".to_owned(),
    };
    assert!(matches!(
        run.engine.run_view_marks(&missing),
        Err(EngineError::NotFound(_))
    ));
    Ok(())
}

#[test]
fn prepare_view_9_one_run_at_a_time_and_none_while_another_is_active() -> Test {
    let run = with_seed()?;
    lock(&run.engine.server)
        .runs
        .keep(Lane::Presence, MonitoredRun::in_progress_for_test());
    assert!(matches!(
        run.engine.run_view_marks(&seed()),
        Err(EngineError::Busy)
    ));
    let mut server = lock(&run.engine.server);
    drop(server.runs.take(&Lane::Presence));
    server
        .runs
        .keep(Lane::ViewMarks, MonitoredRun::in_progress_for_test());
    assert!(server.runs.active(), "other runs wait for this one");
    Ok(())
}

/// A file of a newer version, or a merge left half done, keeps what waits and what she set aside: it is neither shown as
/// nothing nor written over.
#[test]
fn proposals_that_cannot_be_read_are_said_and_never_written_over() -> Test {
    let run = with_two_proposals()?;
    let first = run.engine.paragraph_proposals(&seed())?[0].id.clone();
    let kept = run
        .space
        .path()
        .join(WORK)
        .join(".vivarium/paragraph-proposals.json");
    fs::write(&kept, "{\"proposals\": [{}]}")?;

    for refused in [
        run.engine.paragraph_proposals(&seed()).map(|_| ()),
        run.engine.accept_paragraph_proposal(&seed(), &first),
        run.engine.dismiss_paragraph_proposal(&seed(), &first),
    ] {
        let why = refused.err().ok_or("a refusal")?.to_string();
        assert!(why.contains(".vivarium/paragraph-proposals.json"), "{why}");
    }
    assert_eq!(fs::read_to_string(&kept)?, "{\"proposals\": [{}]}");
    Ok(())
}

/// 0.4.0 read the indented paragraph of the first item as a block of its own, so its block 4 was «Parte 12». Here the
/// item keeps it and block 4 is «Parte 13».
const ESCALETA: &str = "# Escaleta\n\n1. Nora llega al faro.\n\n   Es de noche y llueve.\n\n2. Encuentra la carta.\n\nParte 12. Nora baja al muelle y espera.\n\nParte 13. Lena confiesa lo que hizo con las llaves.\n\nParte 14. Theo se queda.\n";

#[test]
fn a_card_whose_block_number_holds_other_words_is_never_written_over_them() -> Test {
    let run = with_seed()?;
    let work = run.space.path().join(WORK);
    fs::write(work.join("zeed.md"), ESCALETA)?;
    for change in ["replace", "insertAfter"] {
        fs::create_dir_all(work.join(".vivarium"))?;
        let card = json!({ "proposals": [{
            "id": "old", "file": "zeed.md", "block": 4, "revision": store::hash(ESCALETA.as_bytes()),
            "change": change, "before": "Parte 12. Nora baja al muelle y espera.",
            "text": "**Parte 12.** Nora baja al muelle y espera.",
        }] });
        fs::write(
            work.join(".vivarium/paragraph-proposals.json"),
            serde_json::to_vec(&card)?,
        )?;

        let shown = run.engine.paragraph_proposals(&seed())?;
        let accepted = run.engine.accept_paragraph_proposal(&seed(), "old");
        assert_eq!(on_disk(&run)?, ESCALETA, "{change}: nothing was written");
        assert!(matches!(accepted, Err(EngineError::StaleComment)));
        assert!(shown[0].stale, "{change}: it says it cannot be applied");
    }
    Ok(())
}
