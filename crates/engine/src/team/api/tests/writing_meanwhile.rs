//! The author goes on writing while an answer, a check or a reading is on its way: what it finds still reaches her. The fake `codex`
//! waits where its calls say so, she saves, and only then does it go on.

use std::error::Error;
use std::fs;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::base::assistants::Model;
use crate::engine::EngineEvent;
use crate::team::api::tests::codex_runs::{Fake, on_codex};
use crate::team::api::tests::tool_server::{PART_2, Run, Test, WORK, started};
use crate::team::assistants::Task;
use crate::team::chat::{ChatRequest, ChatStage, ChatTurn};
use crate::team::event::TeamEvent;
use crate::team::memory::{self, AgentLayer};
use crate::team::payload::{ReviewSelection, ReviewStage};
use crate::team::review::ReadingRequest;
use crate::text::payload::{Block, BlockEdit, Run as Words};
use crate::tree::payload::BranchMove;
use crate::writing::api::tests::support::ask_in;
use crate::writing::comments::{CommentCard, CommentRange};
use crate::writing::payload::BranchView;

const STAYS: &str = "—No hace falta que te quedes —dijo Nora.";
const BETTER: &str = "—Vete a casa —dijo Nora.";
const SILENCE: &str = "Durante un rato solo se oyó el agua contra los pilotes.";
const BAR: &str = "En el bar del puerto alguien silbaba una canción.";
const SHORTER: &str = "Solo se oía el agua.";
const BELL: &str = "roots/objects/campana.md";
/// Where the fake waits until it is let go.
const HOLD: &str = "hold";
/// The check against the work's facts, and the lens it reads with.
const CHECK: (Task, &str) = (Task::Consistency, "continuity");
/// The reading of the writing, and the first of its lenses.
const WRITING: (Task, &str) = (Task::Review, "craft");

/// One call of a tool, as the fake sends it.
fn call(tool: &str, arguments: &Value) -> String {
    json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call",
        "params": { "name": tool, "arguments": arguments } })
    .to_string()
}

fn card(quote: &str, replacement: &str) -> String {
    call(
        "propose_prose",
        &json!({ "quote": quote, "replacement": replacement, "rationale": "Más directo." }),
    )
}

fn finding(quote: &str, label: &str, root: Option<&str>) -> String {
    call(
        "propose_comment",
        &json!({ "branch": PART_2, "quote": quote, "label": label, "root": root,
            "rationale": "Mira esto." }),
    )
}

fn lens(id: &str) -> String {
    call("begin_lens", &json!({ "lens": id }))
}

fn whole() -> String {
    call("read_branch", &json!({ "branch": PART_2 }))
}

/// The root is read before anything is said against it.
fn bell() -> String {
    call("read_root", &json!({ "root": BELL }))
}

/// The work with `task` on the fake, which will make those calls.
fn ready(task: Task, calls: &[String]) -> Result<(Run, Fake), Box<dyn Error>> {
    let run = started()?;
    let work = run.space.path().join(WORK);
    fs::create_dir_all(work.join("roots/objects"))?;
    fs::write(
        work.join(BELL),
        "---\ntype: Object\ntitle: La campana\n---\n\nSuena a las diez.\n",
    )?;
    // The readings come from the work's kit.
    fs::write(
        work.join("index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: serial\n---\n",
    )?;
    run.open_work()?;
    on_codex(&run.engine, &[task])?;
    let fake = Fake::new(&run.engine)?;
    fake.set("call", &calls.join("\n"))?;
    let started = json!({ "type": "thread.started", "thread_id": "t" });
    fake.set("started", &format!("{started}\n"))?;
    Ok((run, fake))
}

fn until<T>(
    missing: &str,
    mut look: impl FnMut() -> Result<Option<T>, Box<dyn Error>>,
) -> Result<T, Box<dyn Error>> {
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        if let Some(found) = look()? {
            return Ok(found);
        }
        if Instant::now() > end {
            return Err(missing.into());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn held(fake: &Fake) -> Test {
    until("the run never got there", || {
        Ok(fake.read("held").is_ok().then_some(()))
    })
}

/// Asks for a change on the second part. The answer leaves `cards` and stays open until it is let go.
fn asked(cards: &[String]) -> Result<(Run, Fake), Box<dyn Error>> {
    let (run, fake) = asking(None, &[cards.join("\n"), HOLD.to_owned()])?;
    fake.called()?;
    Ok((run, fake))
}

/// Asks about the second part, or about its paragraph that says `passage`, up to where the fake waits.
fn asking(passage: Option<&str>, calls: &[String]) -> Result<(Run, Fake), Box<dyn Error>> {
    let (run, fake) = ready(Task::Chat, calls)?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let selection = passage.map(|words| chosen(&view, words)).transpose()?;
    let request = ChatRequest::Send {
        conversation_id: None,
        branch_id: Some(PART_2.to_owned()),
        text: "Arréglalo.".to_owned(),
        selection,
        model: None,
        model_name: None,
        panel: None,
        screen: None,
        prepare: None,
    };
    run.engine.start_chat(WORK.to_owned(), request)?;
    held(&fake)?;
    Ok((run, fake))
}

/// She writes `text` in place of the paragraph that holds `old`, and the app saves it.
fn writes(run: &Run, old: &str, text: &str) -> Test {
    let view = run.engine.open_branch(WORK, PART_2)?;
    let edits = view.blocks.into_iter().map(|block| match block {
        Block::Paragraph { id, runs, .. } if said(&runs).contains(old) => BlockEdit::Paragraph {
            id: Some(id),
            runs: vec![Words {
                text: text.to_owned(),
                bold: false,
                italic: false,
                strike: false,
                code: false,
                link: None,
            }],
        },
        other => other.unchanged_edit(),
    });
    run.engine
        .save_branch(WORK, PART_2, edits.collect(), &view.revision, false, None)?;
    Ok(())
}

fn said(runs: &[Words]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

/// Lets the answer end, and gives the turn as it was kept.
fn ended(run: &Run, fake: &Fake) -> Result<ChatTurn, Box<dyn Error>> {
    fake.set("go", "")?;
    until("the answer was never kept", || {
        let turn = run
            .engine
            .conversations(WORK)?
            .into_iter()
            .flat_map(|conversation| conversation.turns)
            .next_back();
        Ok(turn.filter(|turn| turn.stage != ChatStage::Thinking))
    })
}

fn cards(run: &Run) -> Result<Vec<CommentCard>, Box<dyn Error>> {
    let revision = run.engine.open_branch(WORK, PART_2)?.revision;
    Ok(run.engine.branch_comments(WORK, PART_2, &revision)?)
}

fn on<'a>(cards: &'a [CommentCard], quote: &str) -> Result<&'a CommentCard, String> {
    cards
        .iter()
        .find(|card| card.comment.quote == quote)
        .ok_or_else(|| format!("the one on «{quote}» was lost"))
}

fn prose(run: &Run) -> std::io::Result<String> {
    fs::read_to_string(run.space.path().join(WORK).join(PART_2))
}

#[test]
fn a_card_reaches_her_when_she_wrote_in_another_paragraph_meanwhile() -> Test {
    let (run, fake) = asked(&[card(STAYS, BETTER)])?;
    writes(&run, "Me quedo", "—Me quedo contigo.")?;
    let turn = ended(&run, &fake)?;
    assert_eq!(turn.stage, ChatStage::Done);
    let cards = cards(&run)?;
    assert_eq!(turn.branch_proposals, [cards[0].comment.id.clone()]);
    assert_eq!(cards[0].comment.quote, STAYS);
    assert_eq!(cards[0].comment.proposal.as_deref(), Some(BETTER));
    assert_eq!(cards[0].ranges.len(), 1, "it is on its sentence");
    assert!(prose(&run)?.contains("—Me quedo contigo."), "hers stays");
    Ok(())
}

#[test]
fn a_card_stays_on_its_sentence_when_she_goes_on_in_the_same_paragraph() -> Test {
    let (run, fake) = asked(&[card(SILENCE, SHORTER)])?;
    let more = format!("Callaron. {SILENCE} En el bar del puerto cantaban.");
    writes(&run, "Durante un rato", &more)?;
    assert_eq!(ended(&run, &fake)?.stage, ChatStage::Done);
    let cards = cards(&run)?;
    let placed = on(&cards, SILENCE)?;
    assert_eq!(placed.ranges.len(), 1);
    assert_eq!(placed.ranges[0].start, 10, "after what she put before it");
    Ok(())
}

#[test]
fn a_card_on_a_sentence_she_changed_meanwhile_reaches_her_detached() -> Test {
    let (run, fake) = asked(&[card(STAYS, BETTER), card(SILENCE, SHORTER)])?;
    writes(&run, "No hace falta", "—Puedes irte —dijo Nora.")?;
    let turn = ended(&run, &fake)?;
    assert_eq!(turn.stage, ChatStage::Done);
    assert_eq!(turn.branch_proposals.len(), 2, "neither is lost");
    let cards = cards(&run)?;
    let loose = on(&cards, STAYS)?;
    assert!(loose.ranges.is_empty(), "its sentence is no longer there");
    assert_eq!(loose.comment.proposal.as_deref(), Some(BETTER));
    assert_eq!(on(&cards, SILENCE)?.ranges.len(), 1);
    assert!(prose(&run)?.contains("—Puedes irte —dijo Nora."));
    Ok(())
}

#[test]
fn a_card_on_a_passage_she_goes_on_writing_in_reaches_her() -> Test {
    let short = "solo se oyó el agua";
    let calls = [HOLD.to_owned(), card(short, "se oyó el agua")];
    let paragraph = format!("{SILENCE} {BAR}");
    let (run, fake) = asking(Some(&paragraph), &calls)?;
    writes(
        &run,
        "Durante un rato",
        &format!("{SILENCE} Nadie silbaba."),
    )?;
    assert_eq!(ended(&run, &fake)?.stage, ChatStage::Done);
    fake.called()?;
    assert_eq!(on(&cards(&run)?, short)?.ranges.len(), 1);
    Ok(())
}

#[test]
fn a_card_outside_the_passage_she_asked_about_is_still_refused() -> Test {
    let calls = [HOLD.to_owned(), card(STAYS, BETTER)];
    let paragraph = format!("{SILENCE} {BAR}");
    let (run, fake) = asking(Some(&paragraph), &calls)?;
    writes(&run, "Durante un rato", SILENCE)?;
    assert!(ended(&run, &fake)?.branch_proposals.is_empty());
    assert!(cards(&run)?.is_empty());
    Ok(())
}

/// Starts a reading of the second part, whole or of its paragraph that says `passage`, up to where the fake waits.
fn reading(
    (task, first): (Task, &str),
    passage: Option<&str>,
    calls: &[String],
) -> Result<(Run, Fake), Box<dyn Error>> {
    let (run, fake) = ready(task, calls)?;
    let offered = run.engine.open_work(WORK)?.readings;
    run.engine.serve_work(WORK);
    let reading = offered
        .into_iter()
        .find(|reading| reading.lenses.first().is_some_and(|one| one == first))
        .ok_or("no reading starts with that lens")?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let selection = passage.map(|words| chosen(&view, words)).transpose()?;
    let request = ReadingRequest {
        readings: vec![reading.id],
        revision: view.revision,
        selection,
        model: Some(Model::Codex),
    };
    run.engine
        .start_readings(WORK.to_owned(), PART_2.to_owned(), request, true)?;
    held(&fake)?;
    Ok((run, fake))
}

/// The whole paragraph that says `words`, as she selects it.
fn chosen(view: &BranchView, words: &str) -> Result<ReviewSelection, Box<dyn Error>> {
    let says =
        |block: &&Block| matches!(block, Block::Paragraph { runs, .. } if said(runs) == words);
    let block = view.blocks.iter().find(says).ok_or("no such paragraph")?;
    Ok(ReviewSelection {
        revision: view.revision.clone(),
        ranges: vec![CommentRange {
            block_id: block.id().to_owned(),
            start: 0,
            end: u32::try_from(words.encode_utf16().count())?,
        }],
    })
}

/// Lets the reading end, and gives how it ended.
fn read(run: &Run, fake: &Fake) -> Result<ReviewStage, Box<dyn Error>> {
    fake.set("go", "")?;
    until("the reading never ended", || {
        Ok(run.events.try_iter().find_map(|event| match event {
            EngineEvent::Team(TeamEvent::ReviewProgress(progress)) => {
                Some(progress.stage).filter(over)
            }
            _ => None,
        }))
    })
}

fn over(stage: &ReviewStage) -> bool {
    !matches!(
        stage,
        ReviewStage::ReadingBranch | ReviewStage::ReadingContext | ReviewStage::Reviewing
    )
}

/// Puts the second part in a new chapter, and says where it is now.
fn moved_away(run: &Run) -> Result<String, Box<dyn Error>> {
    let episode = "branches/ep3-harvest-festival/branch.md";
    let chapter = run
        .engine
        .add_branch(WORK, Some(episode), Some("chapter"))?
        .id;
    let into = BranchMove::Into { target: chapter };
    Ok(run.engine.move_branch(WORK, PART_2, &into)?.id)
}

/// The answer ended well and its card is on the part where it is at `now`, which the turn names.
fn reached(run: &Run, turn: &ChatTurn, now: &str) -> Test {
    assert_eq!(turn.stage, ChatStage::Done);
    assert_eq!(turn.part(), Some(now));
    let revision = run.engine.open_branch(WORK, now)?.revision;
    on(&run.engine.branch_comments(WORK, now, &revision)?, STAYS)?;
    Ok(())
}

#[test]
fn a_card_reaches_her_when_the_part_moved_while_the_answer_was_on_its_way() -> Test {
    let (run, fake) = asked(&[card(STAYS, BETTER)])?;
    let now = moved_away(&run)?;
    reached(&run, &ended(&run, &fake)?, &now)
}

/// The tools are called after she moved it: the conversation still says where it was.
#[test]
fn a_card_made_after_the_part_moved_is_made_about_it_where_it_is() -> Test {
    let (run, fake) = asking(None, &[HOLD.to_owned(), card(STAYS, BETTER)])?;
    let now = moved_away(&run)?;
    reached(&run, &ended(&run, &fake)?, &now)
}

/// It asks for the part by the place it was told when the conversation began.
#[test]
fn a_part_asked_for_by_the_place_it_had_is_read_where_it_is() -> Test {
    let (run, fake) = asking(None, &[HOLD.to_owned(), whole()])?;
    moved_away(&run)?;
    ended(&run, &fake)?;
    let told = fake.read("called")?;
    assert!(told.contains(SILENCE), "{told}");
    Ok(())
}

#[test]
fn a_memory_that_holds_from_a_part_that_moved_holds_from_it_where_it_is() -> Test {
    let memory = json!({ "layer": "work", "target": "memory/faro", "operation": "add",
        "text": "Nadie cuida el faro.", "title": "El faro", "kind": "agreement",
        "valid_from": PART_2 });
    let calls = [HOLD.to_owned(), call("propose_memory", &memory)];
    let (run, fake) = asking(None, &calls)?;
    let now = moved_away(&run)?;
    ended(&run, &fake)?;
    let told = fake.read("called")?;
    let layers = run.engine.layers(Some(WORK))?;
    let from: Vec<_> = memory::tray_waiting(&layers, AgentLayer::Work)
        .into_iter()
        .map(|item| item.valid_from)
        .collect();
    assert_eq!(from, [Some(now)], "{told}");
    Ok(())
}

#[test]
fn a_card_is_still_refused_when_the_part_was_deleted_while_the_answer_was_on_its_way() -> Test {
    let (run, fake) = asking(None, &[HOLD.to_owned(), card(STAYS, BETTER)])?;
    // A space with versions: nothing is deleted from one that keeps none.
    ask_in(run.space.path(), &["init", "-q", "-b", "main"])?;
    run.engine.delete_branch(WORK, PART_2)?;
    ended(&run, &fake)?;
    let told = fake.read("called")?;
    assert!(told.contains("the branch cannot be read"), "{told}");
    Ok(())
}

#[test]
fn the_words_she_chose_are_found_where_their_part_went() -> Test {
    let (run, fake) = asking(Some(STAYS), &[HOLD.to_owned()])?;
    let message = json!({ "type": "item.completed",
        "item": { "type": "agent_message", "text": format!("Donde dice «{STAYS}», sobra.") } });
    fake.set(
        "events",
        &format!("{message}\n{{\"type\":\"turn.completed\"}}\n"),
    )?;
    let now = moved_away(&run)?;
    let turn = ended(&run, &fake)?;
    let cited: Vec<_> = turn
        .citations
        .iter()
        .filter_map(|citation| citation.place.as_ref())
        .map(|place| place.id.as_str())
        .collect();
    assert_eq!(cited, [now.as_str()]);
    Ok(())
}

#[test]
fn a_question_asked_again_about_a_part_that_moved_is_asked_about_it() -> Test {
    let (run, fake) = asking(None, &[HOLD.to_owned()])?;
    let id = run.engine.conversations(WORK)?.remove(0).id;
    run.engine.stop_chat(WORK, &id);
    let now = moved_away(&run)?;
    assert_eq!(
        run.engine.conversations(WORK)?[0].turns[0].part(),
        Some(now.as_str())
    );
    fake.set("call", &card(STAYS, BETTER))?;
    let again = ChatRequest::Retry {
        conversation_id: id,
        model: None,
        model_name: None,
        panel: None,
        screen: None,
    };
    run.engine.start_chat(WORK.to_owned(), again)?;
    reached(&run, &ended(&run, &fake)?, &now)?;
    let told = fake.read("prompt")?;
    assert!(
        told.contains(&format!("on Vivarium branch id {now:?}")),
        "{told}"
    );
    Ok(())
}

/// Asks for a draft at the end of the second part.
fn draft_asked(run: &Run) -> Test {
    let view = run.engine.open_branch(WORK, PART_2)?;
    let block = view.blocks.last().ok_or("no block")?;
    let request = serde_json::from_value(json!({ "kind": "request", "model": null,
        "direction": "Que nadie cuide el faro.", "cursor": { "blockId": block.id(), "offset": 0 } }))?;
    run.engine.draft_action(WORK, PART_2, request)?;
    Ok(())
}

/// What the app is told once the draft under way is over.
fn draft_ended(run: &Run) -> Result<Value, Box<dyn Error>> {
    until("the draft was never kept", || {
        Ok(match run.events.try_recv() {
            Ok(EngineEvent::Team(TeamEvent::DraftUpdated(update))) => Some(json!(update)),
            _ => None,
        })
    })
}

#[test]
fn a_draft_being_written_about_a_part_she_moved_is_seen_and_stopped_where_the_part_is() -> Test {
    let (run, fake) = ready(Task::Draft, &[HOLD.to_owned()])?;
    draft_asked(&run)?;
    held(&fake)?;
    let now = moved_away(&run)?;
    let writing = json!(run.engine.draft_state(WORK, &now)?);
    assert_eq!(writing["stage"], "thinking", "{writing}");
    let stop = serde_json::from_value(json!({ "kind": "stop" }))?;
    let stopped = json!(run.engine.draft_action(WORK, &now, stop)?);
    assert_ne!(stopped["stage"], "thinking", "{stopped}");
    assert_eq!(draft_ended(&run)?["branchId"], now);
    Ok(())
}

#[test]
fn a_draft_reaches_her_where_its_part_went_while_it_was_being_written() -> Test {
    let draft = json!({ "prose": "Nadie cuidaba el faro.", "advances": "Nada.",
        "invented": "Nada.", "decided": "Nada." });
    let calls = [
        HOLD.to_owned(),
        call("read_decisions", &json!({})),
        call("propose_draft", &draft),
    ];
    let (run, fake) = ready(Task::Draft, &calls)?;
    draft_asked(&run)?;
    held(&fake)?;
    let now = moved_away(&run)?;
    fake.set("go", "")?;
    let update = draft_ended(&run)?;
    assert_eq!(update["stage"], "done", "{update}");
    assert_eq!(update["branchId"], now, "{update}");
    let state = json!(run.engine.draft_state(WORK, &now)?);
    assert_eq!(
        state["versions"].as_array().map(Vec::len),
        Some(1),
        "{state}"
    );
    Ok(())
}

#[test]
fn a_check_goes_on_when_she_writes_before_it_reads_the_part() -> Test {
    let found = finding(STAYS, "continuidad", Some(BELL));
    let calls = [lens(CHECK.1), bell(), HOLD.to_owned(), whole(), found];
    let (run, fake) = reading(CHECK, None, &calls)?;
    writes(&run, "Me quedo", "—Me quedo contigo.")?;
    read(&run, &fake)?;
    fake.called()?;
    assert_eq!(on(&cards(&run)?, STAYS)?.ranges.len(), 1);
    Ok(())
}

#[test]
fn a_check_keeps_what_it_found_on_a_sentence_she_changed_meanwhile() -> Test {
    let calls = [
        lens(CHECK.1),
        bell(),
        whole(),
        finding(STAYS, "continuidad", Some(BELL)),
        finding(SILENCE, "continuidad", Some(BELL)),
        HOLD.to_owned(),
    ];
    let (run, fake) = reading(CHECK, None, &calls)?;
    writes(&run, "No hace falta", "—Puedes irte —dijo Nora.")?;
    assert_eq!(read(&run, &fake)?, ReviewStage::Done);
    let cards = cards(&run)?;
    assert!(on(&cards, STAYS)?.ranges.is_empty(), "it is detached");
    assert_eq!(on(&cards, SILENCE)?.ranges.len(), 1);
    Ok(())
}

#[test]
fn a_reading_of_a_passage_goes_on_when_she_writes_around_it() -> Test {
    let found = finding("te quedes", "gusto", None);
    let calls = [lens(WRITING.1), HOLD.to_owned(), whole(), found];
    let (run, fake) = reading(WRITING, Some(STAYS), &calls)?;
    writes(&run, "Me quedo", "—Me quedo contigo.")?;
    read(&run, &fake)?;
    fake.called()?;
    assert_eq!(on(&cards(&run)?, "te quedes")?.ranges.len(), 1);
    Ok(())
}
