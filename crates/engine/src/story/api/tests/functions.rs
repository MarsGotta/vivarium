//! Character function and setups and payoffs through the engine on a real author space: what the
//! reads say, what the close proposes and writes, what the assistants can ask and what they are refused.

use std::fs;

use serde_json::{Value, json};
use vivarium_core::{Move, read_moves};

use crate::base::locks::lock;
use crate::store::{self, Directory};
use crate::story::functions::{CellState, FunctionWarning};
use crate::story::setups::SetupKind;
use crate::team::api::tests::tool_server::{PART_1, PART_2, Run, Test, WORK, files, opened, text};
use crate::team::closing::{FunctionProposal, PlanProposal, Record};
use crate::team::payload::{CloseDecision, CloseKind, CloseProposal};
use crate::text::scenes::SceneAction;
use crate::tree::payload::BranchMove;
use crate::writing::api::tests::support::ask_in;

const CHAPTER_DIR: &str = "branches/ep3-harvest-festival/ch-05-iris";

fn path(run: &Run, relative: &str) -> std::path::PathBuf {
    run.space.path().join(WORK).join(relative)
}

fn write(run: &Run, relative: &str, source: &str) -> Test {
    let file = path(run, relative);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(file, source)?;
    Ok(())
}

fn source(run: &Run, relative: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(path(run, relative))?)
}

fn ask(run: &Run, name: &str, arguments: Value) -> Result<Value, Box<dyn std::error::Error>> {
    let said = answer(run, name, arguments)?;
    assert_ne!(said.0, Some(true), "{name}: {}", said.1);
    Ok(serde_json::from_str(&said.1)?)
}

fn answer(
    run: &Run,
    name: &str,
    arguments: Value,
) -> Result<(Option<bool>, String), Box<dyn std::error::Error>> {
    let vivarium = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let object = arguments.as_object().cloned().unwrap_or_default();
    let result = vivarium.try_tool(name, object);
    Ok((result.is_error, text(&result)))
}

fn part_file(order: u32, status: &str, moves: Option<&[&str]>, prose: &str) -> String {
    let moves = match moves {
        None => String::new(),
        Some([]) => "x-vivarium-moves: []\n".to_owned(),
        Some(lines) => format!(
            "x-vivarium-moves:\n{}",
            lines
                .iter()
                .map(|line| format!("  - \"{line}\"\n"))
                .collect::<String>()
        ),
    };
    format!(
        "---\ntype: Branch\nx-vivarium-level: part\ntitle: \"Parte {order}\"\nstatus: {status}\nx-vivarium-order: {order}\n{moves}---\n\n{prose}\n"
    )
}

/// Five parts of one chapter that name Iris and Nora, two characters, an arc the outline announces and
/// three threads: the work the checks read.
fn tide() -> Result<Run, Box<dyn std::error::Error>> {
    let run = opened_with_roots()?;
    let part = |n: u32| format!("{CHAPTER_DIR}/part-{n}.md");
    let prose = "Iris y Nora hablaron en la cocina, y el farol seguía encendido.";
    write(
        &run,
        &part(1),
        &part_file(
            1,
            "stable",
            Some(&["Iris > El deshielo: se atreve a pedir ayuda"]),
            prose,
        ),
    )?;
    write(
        &run,
        &part(2),
        &part_file(2, "stable", Some(&["Iris: vuelve al puerto"]), prose),
    )?;
    for order in 3..=5 {
        write(
            &run,
            &part(order),
            &part_file(order, "draft", Some(&["Iris: sigue"]), prose),
        )?;
    }
    run.engine.open_work(WORK)?;
    Ok(run)
}

fn opened_with_roots() -> Result<Run, Box<dyn std::error::Error>> {
    let run = opened()?;
    write(
        &run,
        "index.md",
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: serial\n---\n",
    )?;
    for (name, title) in [("iris", "Iris"), ("nora", "Nora")] {
        write(
            &run,
            &format!("roots/characters/{name}.md"),
            &format!("---\ntype: Character\ntitle: {title}\n---\n\n{title}.\n"),
        )?;
    }
    write(
        &run,
        "roots/arcs/deshielo.md",
        "---\ntype: Arc\ntitle: El deshielo\nx-vivarium-announced: \"La escaleta promete que Iris y Nora se reconcilian\"\n---\n\nDe la desconfianza a la ayuda.\n",
    )?;
    write(
        &run,
        "outline.md",
        "---\ntype: Outline\n---\n\nEl deshielo entre las dos es lo que mueve la temporada.\n",
    )?;
    Ok(run)
}

#[test]
fn a_character_that_appears_and_moves_nothing_for_three_parts_is_a_warning_with_its_quote() -> Test
{
    let run = tide()?;
    let found = run.engine.story_functions(WORK)?;
    assert!(found.supported);
    assert_eq!((found.quiet_after, found.stalled_after), (3, 3));
    let nora = found
        .warnings
        .iter()
        .find_map(|warning| match warning {
            FunctionWarning::QuietCharacter {
                name,
                parts,
                quote,
                first,
                last,
                ..
            } if name == "Nora" => Some((*parts, quote.clone(), first.clone(), last.clone())),
            _ => None,
        })
        .ok_or("Nora is not a quiet character")?;
    assert!(nora.0 >= 3);
    assert!(nora.1.is_some_and(|quote| quote.contains("Nora")));
    assert!(
        !found.warnings.iter().any(|warning| matches!(
            warning,
            FunctionWarning::QuietCharacter { name, .. } if name == "Iris"
        )),
        "Iris moves something in every part"
    );
    Ok(())
}

#[test]
fn an_announced_arc_that_does_not_advance_for_three_parts_is_a_warning() -> Test {
    let run = tide()?;
    let found = run.engine.story_functions(WORK)?;
    let arc = found
        .warnings
        .iter()
        .find_map(|warning| match warning {
            FunctionWarning::StalledArc {
                name,
                since,
                parts,
                place,
                ..
            } => Some((name.clone(), since.clone(), *parts, place.clone())),
            FunctionWarning::QuietCharacter { .. } => None,
        })
        .ok_or("the arc does not stall")?;
    assert_eq!(arc.0, "El deshielo");
    assert_eq!(
        arc.2, 4,
        "it advanced in the first part and in none of the four after it"
    );
    assert!(arc.1.is_some());
    assert_eq!(arc.3, "outline.md");
    let row = found
        .arcs
        .iter()
        .find(|row| row.name == "El deshielo")
        .ok_or("no arc")?;
    assert!(row.announced && !row.finished);
    assert_eq!(row.advanced_in, [0]);
    Ok(())
}

fn is_stalled(warning: &FunctionWarning) -> bool {
    matches!(warning, FunctionWarning::StalledArc { .. })
}

#[test]
fn a_closed_arc_raises_no_warning() -> Test {
    let run = tide()?;
    write(
        &run,
        "roots/arcs/deshielo.md",
        "---\ntype: Arc\ntitle: El deshielo\nx-vivarium-state: cerrado\n---\n\nHecho.\n",
    )?;
    let found = run.engine.story_functions(WORK)?;
    assert!(!found.warnings.iter().any(is_stalled));
    Ok(())
}

#[test]
fn a_part_the_author_has_not_looked_at_ends_a_quiet_run() -> Test {
    let run = tide()?;
    for order in 3..=4 {
        let file = format!("{CHAPTER_DIR}/part-{order}.md");
        let plain = source(&run, &file)?
            .lines()
            .filter(|line| !line.starts_with("x-vivarium-moves") && !line.starts_with("  - "))
            .collect::<Vec<_>>()
            .join("\n");
        write(&run, &file, &(plain + "\n"))?;
    }
    let found = run.engine.story_functions(WORK)?;
    let nora = found
        .characters
        .iter()
        .find(|row| row.name == "Nora")
        .ok_or("no Nora")?;
    assert_eq!(nora.cells[2].state, CellState::Unseen);
    let long_run = |warning: &FunctionWarning| {
        matches!(
            warning,
            FunctionWarning::QuietCharacter { name, parts, .. } if name == "Nora" && *parts >= 4
        )
    };
    assert!(!found.warnings.iter().any(long_run));
    Ok(())
}

#[test]
fn the_strip_of_a_character_says_what_it_moves_part_by_part() -> Test {
    let run = tide()?;
    let found = run.engine.story_functions(WORK)?;
    let iris = found
        .characters
        .iter()
        .find(|row| row.name == "Iris")
        .ok_or("no Iris")?;
    assert_eq!(iris.cells.len(), found.parts.len());
    assert_eq!(iris.cells[0].state, CellState::Moved);
    assert_eq!(iris.cells[0].moves[0].arc.as_deref(), Some("El deshielo"));
    assert!(iris.cells[0].moves[0].arc_id.is_some());
    assert_eq!(iris.cells[1].moves[0].arc, None);
    Ok(())
}

#[test]
fn reading_the_function_writes_nothing() -> Test {
    let run = tide()?;
    let before = files(run.space.path())?;
    run.engine.story_functions(WORK)?;
    run.engine.story_setups(WORK)?;
    ask(&run, "read_character_functions", json!({}))?;
    ask(&run, "read_setups", json!({}))?;
    assert_eq!(files(run.space.path())?, before);
    Ok(())
}

#[test]
fn the_agents_read_the_function_and_refuse_a_character_the_work_does_not_have() -> Test {
    let run = tide()?;
    let all = ask(&run, "read_character_functions", json!({}))?;
    assert_eq!(all["supported"], true);
    assert_eq!(all["quietAfterParts"], 3);
    assert!(
        all["characters"]
            .as_array()
            .is_some_and(|list| list.len() == 2)
    );
    assert!(
        all["warnings"]
            .as_array()
            .is_some_and(|list| !list.is_empty())
    );
    let one = ask(
        &run,
        "read_character_functions",
        json!({ "character": "roots/characters/iris.md" }),
    )?;
    assert_eq!(one["characters"].as_array().map(Vec::len), Some(1));
    for bad in [
        "../tidewater/index.md",
        "/etc/passwd",
        "roots/../where-we-are.md",
        "roots/characters/nobody.md",
    ] {
        let (error, said) = answer(
            &run,
            "read_character_functions",
            json!({ "character": bad }),
        )?;
        assert_eq!(error, Some(true), "{bad}: {said}");
    }
    let (error, _) = answer(&run, "read_character_functions", json!({ "path": "x" }))?;
    assert_eq!(error, Some(true), "an unknown argument is refused");
    Ok(())
}

// ── The close proposes what a character moves; the author accepts or edits ────────────────────────

fn propose(
    run: &Run,
    branch: &str,
    character: &str,
    arc: Option<&str>,
    moves: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let work = Directory::open(&path(run, ""))?;
    let write = run.engine.close_function(work.path(), branch);
    Ok(write(
        &work,
        FunctionProposal {
            character: character.to_owned(),
            arc: arc.map(str::to_owned),
            moves: moves.to_owned(),
        },
    )?)
}

fn proposals(run: &Run, branch: &str) -> Result<Vec<CloseProposal>, Box<dyn std::error::Error>> {
    let work = Directory::open(&path(run, ""))?;
    Ok(Record::read(&work, branch)?
        .proposals()
        .map(<[_]>::to_vec)
        .unwrap_or_default())
}

#[test]
fn the_close_proposes_a_function_and_accepting_it_writes_only_the_front_matter_of_the_part() -> Test
{
    let run = tide()?;
    let before = source(&run, PART_1)?;
    let id = propose(
        &run,
        PART_1,
        "Nora",
        Some("roots/arcs/deshielo.md"),
        "  le   devuelve la llave ",
    )?;
    assert_eq!(source(&run, PART_1)?, before, "a proposal writes nothing");
    let listed = proposals(&run, PART_1)?;
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].kind, CloseKind::Function);
    assert_eq!(
        listed[0].replacement,
        "Nora > El deshielo: le devuelve la llave"
    );
    assert_eq!(
        propose(
            &run,
            PART_1,
            "Nora",
            Some("roots/arcs/deshielo.md"),
            "le devuelve la llave"
        )?,
        id,
        "a retried request leaves one card"
    );
    run.engine
        .decide_cycle_close(WORK, PART_1, &id, CloseDecision::Accept { edited: None })?;
    let after = source(&run, PART_1)?;
    assert_eq!(
        vivarium_core::split(&after).body,
        vivarium_core::split(&before).body,
        "the author's prose is byte-identical"
    );
    let moves = read_moves(&after).ok_or("no moves")?;
    assert!(moves.contains(&Move {
        who: "Nora".to_owned(),
        arc: Some("El deshielo".to_owned()),
        text: "le devuelve la llave".to_owned()
    }));
    assert!(
        moves.iter().any(|entry| entry.who == "Iris"),
        "the earlier line stays"
    );
    Ok(())
}

#[test]
fn the_part_open_in_the_editor_takes_in_the_function_without_a_conflict() -> Test {
    let run = tide()?;
    run.engine.open_branch(WORK, PART_1)?;
    let id = propose(&run, PART_1, "Nora", None, "ayuda")?;
    run.engine
        .decide_cycle_close(WORK, PART_1, &id, CloseDecision::Accept { edited: None })?;
    // The part is published: scene actions change its text, so the author unlocks it first.
    run.engine.unlock_branch(WORK, PART_1)?;
    let now = store::hash(source(&run, PART_1)?.as_bytes());
    let receipt = run
        .engine
        .scene_action(WORK, PART_1, &now, SceneAction::Ensure)?;
    assert!(
        !receipt.revision.is_empty(),
        "the next save is not an outside edit"
    );
    Ok(())
}

#[test]
fn the_author_can_edit_a_function_and_a_new_one_replaces_the_same_character_and_arc() -> Test {
    let run = tide()?;
    let id = propose(&run, PART_1, "Iris", Some("El deshielo"), "pide perdón")?;
    run.engine.decide_cycle_close(
        WORK,
        PART_1,
        &id,
        CloseDecision::Accept {
            edited: Some("Iris > El deshielo: perdona".to_owned()),
        },
    )?;
    let moves = read_moves(&source(&run, PART_1)?).ok_or("no moves")?;
    let iris: Vec<_> = moves.iter().filter(|entry| entry.who == "Iris").collect();
    assert_eq!(iris.len(), 1, "same character and arc: replaced, not added");
    assert_eq!(iris[0].text, "perdona");
    Ok(())
}

#[test]
fn rejecting_a_function_changes_nothing() -> Test {
    let run = tide()?;
    let before = source(&run, PART_1)?;
    let id = propose(&run, PART_1, "Nora", None, "ayuda")?;
    run.engine.decide_cycle_close(
        WORK,
        PART_1,
        &id,
        CloseDecision::Reject {
            reason: Some("no mueve nada".to_owned()),
        },
    )?;
    assert_eq!(source(&run, PART_1)?, before);
    Ok(())
}

#[test]
fn a_function_for_a_character_or_an_arc_the_work_does_not_have_is_refused() -> Test {
    let run = tide()?;
    assert!(propose(&run, PART_1, "Fantasma", None, "algo").is_err());
    assert!(propose(&run, PART_1, "Nora", Some("Un arco que no existe"), "algo").is_err());
    assert!(propose(&run, PART_1, "Nora", None, "   ").is_err());
    assert!(propose(&run, PART_1, "../outside", None, "algo").is_err());
    assert!(propose(&run, PART_1, "/etc/passwd", None, "algo").is_err());
    assert!(proposals(&run, PART_1)?.is_empty());
    Ok(())
}

// ── Setups and payoffs ───────────────────────────────────────────────────────────────────────────

fn thread(run: &Run, slug: &str, title: &str, state: Option<&str>) -> Test {
    let state = state.map_or_else(String::new, |state| format!("x-vivarium-state: {state}\n"));
    write(
        run,
        &format!("roots/threads/{slug}.md"),
        &format!("---\ntype: Thread\ntitle: {title}\n{state}---\n\nHilo.\n"),
    )
}

/// Part 1 plants the key (open) and the map (closed) and part 2 pays the map and names the letter in a
/// second scene, at the pier: the key was never paid, the letter was never planted.
fn threads_of_two_parts(run: &Run) -> Test {
    thread(run, "llave", "La llave", None)?;
    thread(run, "mapa", "El mapa", Some("cerrado"))?;
    thread(run, "carta", "La carta", Some("cerrado"))?;
    write(
        run,
        PART_1,
        &part_file(
            1,
            "stable",
            None,
            "Iris guardó la llave y el mapa en el cajón.",
        ),
    )?;
    let second = "Nora desplegó el mapa.\n\n* * *\n<!-- scene: bbb222\nplace: El muelle\n-->\n\nIris leyó la carta en voz alta.";
    write(run, PART_2, &part_file(2, "draft", None, second))
}

#[test]
fn a_thread_paid_in_one_scene_with_no_earlier_planting_and_one_planted_and_never_paid_are_found()
-> Test {
    let run = opened_with_roots()?;
    threads_of_two_parts(&run)?;
    let found = run.engine.story_setups(WORK)?;
    assert!(found.supported);
    let by_name = |name: &str| found.items.iter().find(|item| item.name == name);
    let key = by_name("La llave").ok_or("the key is not found")?;
    assert_eq!(key.kind, SetupKind::PlantedNotPaid);
    assert!(key.quote.contains("la llave"));
    assert_eq!(key.branch_id, PART_1);
    let letter = by_name("La carta").ok_or("the letter is not found")?;
    assert_eq!(letter.kind, SetupKind::PaidWithoutSetup);
    assert_eq!(letter.place.as_deref(), Some("El muelle"));
    assert_eq!(letter.scene_index, 1);
    assert_eq!(letter.scene_id.as_deref(), Some("bbb222"));
    assert!(letter.quote.contains("la carta"));
    assert!(
        by_name("El mapa").is_none(),
        "planted in part 1 and paid in part 2"
    );
    Ok(())
}

#[test]
fn a_thread_whose_own_text_links_another_part_is_told_there_too() -> Test {
    let run = opened_with_roots()?;
    threads_of_two_parts(&run)?;
    let link = |part: &str| format!("[ahí](../../{part})");
    for (slug, title, state, body) in [
        ("llave", "La llave", "abierto", link(PART_2)),
        ("carta", "La carta", "cerrado", link(PART_2)),
    ] {
        write(
            &run,
            &format!("roots/threads/{slug}.md"),
            &format!(
                "---\ntype: Thread\ntitle: {title}\nx-vivarium-state: {state}\n---\n\nVuelve {body}.\n"
            ),
        )?;
    }
    let found = run.engine.story_setups(WORK)?;
    let names: Vec<_> = found.items.iter().map(|item| item.name.as_str()).collect();
    // The key comes back in part 2 with other words; the letter links the very part that names it.
    assert_eq!(names, ["La carta"]);
    Ok(())
}

#[test]
fn an_object_is_tracked_like_a_thread_and_the_agents_read_the_setups() -> Test {
    let run = opened_with_roots()?;
    write(
        &run,
        "roots/objects/camara.md",
        "---\ntype: Object\ntitle: La cámara\nx-vivarium-state: cumplido\n---\n\nUna cámara.\n",
    )?;
    write(
        &run,
        PART_2,
        &part_file(2, "draft", None, "Nora encendió la cámara y grabó el beso."),
    )?;
    let asked = ask(&run, "read_setups", json!({}))?;
    let item = &asked["items"][0];
    assert_eq!(item["kind"], "paidWithoutSetup");
    assert_eq!(item["name"], "La cámara");
    assert!(
        item["quote"]
            .as_str()
            .is_some_and(|quote| quote.contains("cámara"))
    );
    let (error, _) = answer(&run, "read_setups", json!({ "root": "../x" }))?;
    assert_eq!(error, Some(true), "read_setups takes no arguments");
    Ok(())
}

// ── The part of a close moves before its version ─────────────────────────────────────────────────

/// Puts the branch `id` in a new chapter, and says where it is now.
fn moved_away(run: &Run, id: &str) -> Result<String, Box<dyn std::error::Error>> {
    let episode = "branches/ep3-harvest-festival/branch.md";
    let chapter = run
        .engine
        .add_branch(WORK, Some(episode), Some("chapter"))?
        .id;
    let into = BranchMove::Into { target: chapter };
    Ok(run.engine.move_branch(WORK, id, &into)?.id)
}

/// The third part, in a space with git, with a close that proposed what Nora and Iris move there.
fn closing() -> Result<(Run, String, [String; 2]), Box<dyn std::error::Error>> {
    let run = tide()?;
    ask_in(run.space.path(), &["init", "-q", "-b", "main"])?;
    let part = format!("{CHAPTER_DIR}/part-3.md");
    let nora = propose(&run, &part, "Nora", None, "ayuda")?;
    let iris = propose(&run, &part, "Iris", None, "pide perdón")?;
    let work = Directory::open(&path(&run, ""))?;
    Record::read(&work, &part)?.prepare(&mut run.engine.state().store)?;
    Ok((run, part, [nora, iris]))
}

/// The version of the close holds the lines of these decisions.
fn versioned(run: &Run, ids: &[String]) -> Test {
    let file = format!("HEAD:{WORK}/.vivarium/decisions.jsonl");
    let log = ask_in(run.space.path(), &["show", &file])?;
    assert!(ids.iter().all(|id| log.contains(id)), "{log}");
    Ok(())
}

const fn accepted() -> CloseDecision {
    CloseDecision::Accept { edited: None }
}

#[test]
fn the_version_of_a_close_holds_what_was_decided_before_its_part_moved() -> Test {
    let (run, part, ids) = closing()?;
    for id in &ids {
        let no = CloseDecision::Reject { reason: None };
        run.engine.decide_cycle_close(WORK, &part, id, no)?;
    }
    let now = moved_away(&run, &part)?;
    run.engine.finish_cycle_close(WORK, &now)?;
    versioned(&run, &ids)
}

#[test]
fn a_close_whose_acceptances_were_made_before_its_part_moved_is_saved() -> Test {
    let (run, part, ids) = closing()?;
    for id in &ids {
        run.engine.decide_cycle_close(WORK, &part, id, accepted())?;
    }
    let now = moved_away(&run, &part)?;
    run.engine.finish_cycle_close(WORK, &now)?;
    versioned(&run, &ids)
}

#[test]
fn a_close_goes_on_where_its_part_is_after_it_moved() -> Test {
    let (run, part, [nora, iris]) = closing()?;
    run.engine
        .decide_cycle_close(WORK, &part, &nora, accepted())?;
    let now = moved_away(&run, &part)?;
    run.engine
        .decide_cycle_close(WORK, &now, &iris, accepted())?;
    run.engine.finish_cycle_close(WORK, &now)?;
    let moves = read_moves(&source(&run, &now)?).ok_or("no moves")?;
    let who: Vec<&str> = moves.iter().map(|one| one.who.as_str()).collect();
    assert!(
        ["Nora", "Iris"].iter().all(|name| who.contains(name)),
        "{who:?}"
    );
    versioned(&run, &[nora, iris])
}

/// Makes the parts of the work hold their own plan, as no shipped kit does.
fn plans_in_parts(run: &Run) -> Test {
    let types = run.engine.work_types(WORK)?.types;
    let mut info = types
        .into_iter()
        .map(|one| one.info)
        .find(|info| info.id == "part")
        .ok_or("no parts")?;
    info.holds_plan = true;
    run.engine.save_work_type(WORK, &info)?;
    Ok(())
}

/// Two changes to the plan of the third part, where that plan is the part itself.
fn closing_its_own_plan() -> Result<(Run, String, [String; 2]), Box<dyn std::error::Error>> {
    let run = tide()?;
    ask_in(run.space.path(), &["init", "-q", "-b", "main"])?;
    plans_in_parts(&run)?;
    let part = format!("{CHAPTER_DIR}/part-3.md");
    let work = Directory::open(&path(&run, ""))?;
    let propose = |quote: &str| {
        let change = PlanProposal {
            quote: quote.to_owned(),
            replacement: format!("{quote}, de noche"),
            question: "¿Cuándo pasa?".to_owned(),
        };
        let mut record = Record::read(&work, &part)?;
        record.propose_plan(&mut run.engine.state().store, &work, &part, change)
    };
    let ids = [
        propose("hablaron en la cocina")?,
        propose("el farol seguía encendido")?,
    ];
    Record::read(&work, &part)?.prepare(&mut run.engine.state().store)?;
    Ok((run, part, ids))
}

#[test]
fn a_change_to_the_plan_a_part_holds_itself_goes_where_the_part_went() -> Test {
    let (run, part, [before, after]) = closing_its_own_plan()?;
    run.engine
        .decide_cycle_close(WORK, &part, &before, accepted())?;
    let now = moved_away(&run, &part)?;
    run.engine
        .decide_cycle_close(WORK, &now, &after, accepted())?;
    run.engine.finish_cycle_close(WORK, &now)?;
    let text = source(&run, &now)?;
    assert_eq!(text.matches(", de noche").count(), 2, "{text}");
    versioned(&run, &[before, after])
}

#[test]
fn a_close_whose_part_held_its_plan_and_moved_after_accepting_is_saved() -> Test {
    let (run, part, ids) = closing_its_own_plan()?;
    for id in &ids {
        run.engine.decide_cycle_close(WORK, &part, id, accepted())?;
    }
    let now = moved_away(&run, &part)?;
    run.engine.finish_cycle_close(WORK, &now)?;
    versioned(&run, &ids)
}
