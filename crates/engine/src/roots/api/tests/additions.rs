//! «Añadir a una raíz» and «Quién sabe qué» over a real work: bytes, footnotes, undo, publishing and
//! a suspicion that is never read as knowledge.

use std::fs;

use crate::notebook::api::tests::decisions::write;
use crate::roots::additions::{
    AdditionAs, AdditionOutcome, AdditionRequest, AdditionSource, NewRootRequest, Resolution,
};
use crate::story::discoveries::{DiscoveryChange, Stands};
use crate::story::index::MapKnowledge;
use crate::story::who_knows::{KnowsCell, KnowsState};
use crate::team::api::tests::tool_server::{EPISODE, PART_1, PART_2, Run, Test, WORK, opened};
use crate::tree::payload::BranchMove;

const PLACE: &str = "roots/places/casa.md";
const CASA: &str = "---\ntype: Place\ntitle: Casa de los Vance  # la de la cuesta\nx-otra: [1]\nstatus: stable\n---\n\nHuele a sal.[^2]\n\n[^2]: de antes\n";
const THEO: &str = "roots/characters/theo.md";
const THEO_TEXT: &str = "---\ntype: Character\ntitle: Theo Marlow\nx-vivarium-fields:\n  - label: Barca\n    value: Una chalupa azul\n---\n";
const NORA: &str = "roots/characters/nora.md";
const SECRET: &str = "roots/secrets/cartas.md";

type Made<T> = Result<T, Box<dyn std::error::Error>>;

fn set_up() -> Made<Run> {
    let run = opened()?;
    let index = "---\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n---\n";
    let nora = "---\ntype: Character\ntitle: Nora Vance\n---\n";
    let secret = "---\ntype: Secret\ntitle: Las cartas\n---\n\nNora las lleva en el abrigo.\n";
    for (path, text) in [
        ("index.md", index),
        (PLACE, CASA),
        (THEO, THEO_TEXT),
        (NORA, nora),
        (SECRET, secret),
    ] {
        write(&run, path, text)?;
    }
    Ok(run)
}

fn source(document: &str, words: &str) -> AdditionSource {
    AdditionSource {
        document: Some(document.to_owned()),
        words: words.to_owned(),
        block_id: None,
        from_ai: false,
        title: None,
    }
}

fn request(root: &str, keep: AdditionAs, text: &str) -> AdditionRequest {
    AdditionRequest {
        source: source(PART_2, text),
        root_id: root.to_owned(),
        keep,
        text: text.to_owned(),
        resolution: None,
    }
}

fn object(name: &str, alias: bool) -> NewRootRequest {
    NewRootRequest {
        source: source(PART_2, "el farol"),
        name: name.to_owned(),
        type_id: "Object".to_owned(),
        alias,
    }
}

fn read(run: &Run, path: &str) -> Made<String> {
    Ok(fs::read_to_string(run.space.path().join(WORK).join(path))?)
}

fn added(outcome: AdditionOutcome) -> Made<String> {
    match outcome {
        AdditionOutcome::Added { id, .. } => Ok(id),
        _ => Err("nothing was added".into()),
    }
}

fn keep(run: &Run, asked: &AdditionRequest) -> Made<String> {
    added(run.engine.add_to_root(WORK, asked)?)
}

fn atmosphere() -> AdditionAs {
    AdditionAs::Field {
        key: "x-vivarium-atmosphere".to_owned(),
    }
}

/// The new lines go where they belong and every other byte stays.
fn spliced(run: &Run) -> Test {
    let written = read(run, PLACE)?;
    let start = "---\ntype: Place\ntitle: Casa de los Vance  # la de la cuesta\nx-otra: [1]\nstatus: stable\n---\n\nHuele a sal.[^2]\n\n## Cómo se siente estar ahí\n\nLa linterna gira.[^3]\n\n[^2]: de antes\n\n[^3]: [";
    let end = format!("](../../{PART_2}), borrador\n");
    assert!(written.starts_with(start), "{written}");
    assert!(written.ends_with(&end), "{written}");
    Ok(())
}

#[test]
fn e68_a_fact_is_spliced_with_the_next_footnote_and_undo_gives_the_exact_bytes() -> Test {
    let run = set_up()?;
    let part = read(&run, PART_2)?;
    let asked = request(PLACE, atmosphere(), "La linterna gira.");
    let id = keep(&run, &asked)?;
    spliced(&run)?;
    assert_eq!(read(&run, PART_2)?, part, "the part's text never changes");
    assert_eq!(run.engine.part_additions(WORK, PART_2)?.len(), 1);
    // Already kept: nothing is written twice.
    let again = run.engine.add_to_root(WORK, &asked)?;
    assert!(matches!(again, AdditionOutcome::Saved { .. }));
    taken_back(&run, &id)
}

fn taken_back(run: &Run, id: &str) -> Test {
    run.engine.undo_addition(WORK, id)?;
    assert_eq!(read(run, PLACE)?, CASA);
    assert!(run.engine.part_additions(WORK, PART_2)?.is_empty());
    Ok(())
}

#[test]
fn a_crlf_root_keeps_its_line_ends() -> Test {
    let run = set_up()?;
    write(&run, PLACE, &CASA.replace('\n', "\r\n"))?;
    let id = keep(&run, &request(PLACE, atmosphere(), "La linterna gira."))?;
    let written = read(&run, PLACE)?;
    assert_eq!(
        written.matches('\n').count(),
        written.matches("\r\n").count()
    );
    run.engine.undo_addition(WORK, &id)?;
    assert_eq!(read(&run, PLACE)?, CASA.replace('\n', "\r\n"));
    Ok(())
}

#[test]
fn undo_says_so_when_the_file_changed_since() -> Test {
    let run = set_up()?;
    let id = keep(&run, &request(PLACE, AdditionAs::Quote, "Una frase."))?;
    let edited = read(&run, PLACE)? + "Algo más.\n";
    write(&run, PLACE, &edited)?;
    assert!(run.engine.undo_addition(WORK, &id).is_err());
    assert_eq!(read(&run, PLACE)?, edited);
    Ok(())
}

#[test]
fn e69_a_new_root_is_a_draft_with_the_part_as_source_and_undo_removes_it() -> Test {
    let run = set_up()?;
    let asked = object("El farol de Iris", true);
    let id = added(run.engine.create_addition_root(WORK, &asked)?)?;
    let path = "roots/objects/el-farol-de-iris.md";
    let written = read(&run, path)?;
    for held in [
        "status: draft\n",
        "x-vivarium-alias: [\"el farol\"]",
        PART_2,
    ] {
        assert!(written.contains(held), "{written}");
    }
    run.engine.undo_addition(WORK, &id)?;
    assert!(!run.space.path().join(WORK).join(path).exists());
    Ok(())
}

fn barca() -> AdditionRequest {
    let field = AdditionAs::Field {
        key: "own:Barca".to_owned(),
    };
    request(THEO, field, "Una chalupa gris")
}

#[test]
fn e70_a_field_that_says_something_else_writes_nothing_until_she_chooses() -> Test {
    let run = set_up()?;
    let outcome = run.engine.add_to_root(WORK, &barca())?;
    assert!(
        matches!(&outcome, AdditionOutcome::Conflict { existing, .. } if existing == "Una chalupa azul")
    );
    assert_eq!(read(&run, THEO)?, THEO_TEXT);
    Ok(())
}

#[test]
fn e70_changing_the_sheet_replaces_the_value_and_keeping_both_adds_it() -> Test {
    let run = set_up()?;
    let mut asked = barca();
    asked.resolution = Some(Resolution::Replace);
    let id = keep(&run, &asked)?;
    let changed = THEO_TEXT.replace("Una chalupa azul", "\"Una chalupa gris\"");
    assert_eq!(read(&run, THEO)?, changed);
    run.engine.undo_addition(WORK, &id)?;
    asked.resolution = Some(Resolution::Both);
    keep(&run, &asked)?;
    let both = read(&run, THEO)?;
    assert!(both.starts_with(THEO_TEXT), "{both}");
    assert!(both.contains("## Barca\n\nUna chalupa gris[^1]"), "{both}");
    Ok(())
}

/// The sheet calls the field by another of its names and writes it with emphasis.
#[test]
fn replacing_a_value_of_the_data_sheet_changes_that_cell_and_nothing_else() -> Test {
    let run = set_up()?;
    let sheet = "---\ntype: Character\ntitle: Theo Marlow\n---\n\n| Campo | Dato |\n| --- | --- |\n| **Rol** | Quien busca **a Iris** |\n| Barca | Quien busca a Iris |\n\nQuien busca a Iris.\n";
    write(&run, THEO, sheet)?;
    let role = AdditionAs::Field {
        key: "x-vivarium-role".to_owned(),
    };
    let mut asked = request(THEO, role, "Quien se esconde");
    asked.resolution = Some(Resolution::Replace);
    keep(&run, &asked)?;
    let changed = sheet.replace("Quien busca **a Iris**", "Quien se esconde");
    assert_eq!(read(&run, THEO)?, changed);
    Ok(())
}

/// Theo's root already in the new format, saying the boat is blue.
const THEO_NEW: &str = "---\ntype: Character\ntitle: Theo Marlow\nx-vivarium-properties:\n  - name: Barca\n    holds: text\n    values:\n      - value: Una chalupa azul\n---\n";

fn changes_from(text: &str) -> Test {
    let run = set_up()?;
    fs::write(run.space.path().join(WORK).join(THEO), text)?;
    let mut asked = barca();
    let outcome = run.engine.add_to_root(WORK, &asked)?;
    assert!(
        matches!(&outcome, AdditionOutcome::Conflict { existing, since: Some(_), .. } if existing == "Una chalupa azul"),
        "{outcome:?}"
    );
    assert_eq!(read(&run, THEO)?, text);
    asked.resolution = Some(Resolution::Since);
    let id = keep(&run, &asked)?;
    let written = read(&run, THEO)?;
    let held = "      - value: Una chalupa azul\n      - value: Una chalupa gris\n        since: ../../branches/";
    assert!(written.contains(held), "{written}");
    run.engine.undo_addition(WORK, &id)?;
    assert_eq!(read(&run, THEO)?, text);
    Ok(())
}

#[test]
fn e70_changes_from_keeps_what_it_said_until_that_part_in_either_format() -> Test {
    changes_from(THEO_TEXT)?;
    changes_from(THEO_NEW)
}

#[test]
fn e70_a_mistake_is_changed_altogether_in_a_converted_root() -> Test {
    let run = set_up()?;
    fs::write(run.space.path().join(WORK).join(THEO), THEO_NEW)?;
    let mut asked = barca();
    asked.resolution = Some(Resolution::Replace);
    keep(&run, &asked)?;
    let written = read(&run, THEO)?;
    assert_eq!(written, THEO_NEW.replace("chalupa azul", "chalupa gris"));
    Ok(())
}

/// What the table says of Theo and the letters at the end of `part`.
fn theo_at(run: &Run, part: &str, drafts: bool) -> Made<KnowsCell> {
    let table = run.engine.who_knows(WORK, Some(part), drafts)?;
    let theo = table
        .people
        .iter()
        .position(|person| person.id == THEO)
        .ok_or("no column")?;
    Ok(table.secrets[0].cells[theo].clone())
}

fn theo_suspects() -> Made<Run> {
    let run = set_up()?;
    let learns = AdditionAs::Learns {
        who: THEO.to_owned(),
        suspects: true,
    };
    keep(&run, &request(SECRET, learns, "Theo vio el sobre."))?;
    Ok(run)
}

#[test]
fn a_suspicion_is_never_read_as_knowing() -> Test {
    let run = theo_suspects()?;
    let written = read(&run, SECRET)?;
    let entry = "\"certainty\": \"suspects\"";
    assert!(written.contains(entry), "{written}");
    let map = run.engine.root_knowledge(WORK, SECRET)?;
    assert!(map.iter().all(|row| row.knows.is_empty()));
    assert!(map.iter().any(|row| !row.suspects.is_empty()));
    Ok(())
}

#[test]
fn the_table_draws_a_suspicion_from_its_part_on_and_only_with_drafts() -> Test {
    let run = theo_suspects()?;
    let cell = theo_at(&run, PART_2, true)?;
    assert_eq!(cell.state, KnowsState::Suspects);
    assert!(cell.draft);
    assert_eq!(cell.sentence.as_deref(), Some("Theo vio el sobre."));
    assert_eq!(theo_at(&run, PART_2, false)?.state, KnowsState::Unaware);
    assert_eq!(theo_at(&run, PART_1, true)?.state, KnowsState::Unaware);
    Ok(())
}

/// What «Descubrimientos» says when someone is put at a stage at the end of the second part.
fn stand(who: &str, state: Option<Stands>) -> DiscoveryChange {
    DiscoveryChange::Stand {
        who: who.to_owned(),
        state,
        part: PART_2.to_owned(),
    }
}

#[test]
fn saying_someone_knows_is_written_in_the_secret_and_can_be_undone() -> Test {
    let run = theo_suspects()?;
    let before = read(&run, SECRET)?;
    let changed = run
        .engine
        .change_discovery(WORK, SECRET, &stand(THEO, Some(Stands::Knows)))?;
    assert_eq!(theo_at(&run, PART_2, true)?.state, KnowsState::Knows);
    run.engine.undo_addition(WORK, &changed.undo)?;
    assert_eq!(read(&run, SECRET)?, before);
    Ok(())
}

#[test]
fn e46_two_entries_of_one_person_read_as_suspecting_and_then_knowing() -> Test {
    let run = set_up()?;
    let file = format!(
        "---\ntype: Secret\ntitle: Las cartas\nx-vivarium-known-by:\n  - who: ../characters/theo.md\n    since: ../../{PART_1}\n    certainty: suspects\n  - who: ../characters/theo.md\n    since: ../../{PART_2}\n---\n"
    );
    write(&run, SECRET, &file)?;
    assert_eq!(theo_at(&run, PART_1, true)?.state, KnowsState::Suspects);
    assert_eq!(theo_at(&run, PART_2, true)?.state, KnowsState::Knows);
    run.engine
        .change_discovery(WORK, SECRET, &stand(THEO, None))?;
    assert_eq!(theo_at(&run, PART_2, true)?.state, KnowsState::Unaware);
    Ok(())
}

/// A fact and a new root kept from the part that is not published yet.
fn kept_from_a_draft() -> Made<Run> {
    let run = set_up()?;
    keep(&run, &request(PLACE, atmosphere(), "La linterna gira."))?;
    let asked = object("El farol", false);
    added(run.engine.create_addition_root(WORK, &asked)?)?;
    Ok(run)
}

fn publish(run: &Run) -> Test {
    let view = run.engine.open_branch(WORK, PART_2)?;
    let facts = run.engine.publish_info(WORK, PART_2)?.facts;
    assert!(facts.contains(&"Casa de los Vance".to_owned()), "{facts:?}");
    run.engine
        .publish_branch(WORK, PART_2, None, &view.revision, None)?;
    Ok(())
}

#[test]
fn e47_publishing_the_part_takes_the_draft_word_out_and_turns_its_new_root_firm() -> Test {
    let run = kept_from_a_draft()?;
    publish(&run)?;
    let place = read(&run, PLACE)?;
    assert!(!place.contains("borrador"), "{place}");
    assert!(place.contains("x-otra: [1]"));
    assert!(read(&run, "roots/objects/el-farol.md")?.contains("status: stable\n"));
    keep(&run, &request(PLACE, atmosphere(), "Cruje la madera."))?;
    let after = read(&run, PLACE)?;
    assert!(
        !after.contains("borrador"),
        "a published part gives firm facts"
    );
    Ok(())
}

#[test]
fn a_footnote_under_a_heading_of_her_own_is_her_text_and_no_kept_fact() -> Test {
    let run = set_up()?;
    let own = format!("{CASA}\n## Mis notas\n\nAlgo mío.[^9]\n\n[^9]: [ver](../../{PART_2})\n");
    std::fs::write(
        run.space.path().join(WORK).join("roots/places/casa.md"),
        own,
    )?;
    keep(&run, &request(PLACE, atmosphere(), "La linterna gira."))?;
    let kept = run.engine.root_facts(WORK, PLACE)?;
    let headings: Vec<&str> = kept.iter().map(|fact| fact.heading.as_str()).collect();
    assert_eq!(headings, ["Cómo se siente estar ahí"]);
    Ok(())
}

fn chapter_of(run: &Run, part: &str) -> Result<String, Box<dyn std::error::Error>> {
    let map = run.engine.work_map(WORK, None, Some(part))?;
    map.suggested_group.ok_or_else(|| "no chapter".into())
}

#[test]
fn a_chapter_stands_at_the_end_of_its_last_part() -> Test {
    let run = theo_suspects()?;
    let chapter = chapter_of(&run, PART_2)?;
    let table = run.engine.who_knows(WORK, Some(&chapter), true)?;
    assert_eq!(table.moment.as_deref(), Some(PART_2));
    assert_eq!(theo_at(&run, &chapter, true)?.state, KnowsState::Suspects);
    Ok(())
}

#[test]
fn the_map_of_a_chapter_tells_a_suspicion_from_not_knowing() -> Test {
    let run = theo_suspects()?;
    let chapter = chapter_of(&run, PART_2)?;
    write(
        &run,
        PART_2,
        "---\ntype: Branch\nx-vivarium-level: part\nx-vivarium-order: 2\nstatus: draft\n---\n\nTheo Marlow vio Las cartas.\n",
    )?;
    let map = run.engine.work_map(WORK, Some(&chapter), None)?;
    let theo = map.nodes.iter().find(|node| node.root.id == THEO);
    let fact = theo
        .and_then(|node| node.facts.first())
        .ok_or("nothing about the letters")?;
    assert!(fact.suspects);
    assert!(matches!(fact.state, MapKnowledge::Draft));
    let mut ends = map.edges.iter().map(|edge| [&edge.from, &edge.to]);
    assert!(ends.any(|pair| pair == [THEO, SECRET] || pair == [SECRET, THEO]));
    Ok(())
}

#[test]
fn what_came_from_a_part_still_says_so_once_the_part_moves() -> Test {
    let run = theo_suspects()?;
    keep(&run, &request(PLACE, atmosphere(), "La linterna gira."))?;
    let into = BranchMove::Into {
        target: EPISODE.to_owned(),
    };
    let now = run.engine.move_branch(WORK, PART_2, &into)?.id;
    assert_ne!(now, PART_2);

    let facts = run.engine.root_facts(WORK, PLACE)?;
    let from_there = facts
        .iter()
        .any(|fact| fact.document.as_deref() == Some(now.as_str()) && fact.draft);
    assert!(from_there, "the sheet lost where its fact is from");
    let theo = theo_at(&run, &now, true)?;
    assert_eq!(theo.state, KnowsState::Suspects);
    assert_eq!(theo.sentence.as_deref(), Some("Theo vio el sobre."));
    published_takes_the_draft_word(&run, &now)
}

fn published_takes_the_draft_word(run: &Run, part: &str) -> Test {
    let told = run.engine.publish_info(WORK, part)?.facts;
    for name in ["Casa de los Vance", "Theo Marlow"] {
        assert!(told.iter().any(|fact| fact.contains(name)), "{told:?}");
    }
    let opened = run.engine.open_branch(WORK, part)?;
    run.engine
        .publish_branch(WORK, part, None, &opened.revision, None)?;
    let place = read(run, PLACE)?;
    assert!(!place.contains("borrador"), "{place}");
    Ok(())
}
