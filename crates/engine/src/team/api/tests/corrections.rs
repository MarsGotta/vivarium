//! What the author decided on 19 December, on a real author space: the chat proposes a plot decision as a
//! card that writes nothing until she accepts it, her corrections to the team's cards are kept, a run over
//! them proposes a preference that waits in her review tray, and an old conversation can be deleted and
//! taken back. The model is never in these tests: a client calls the tools as an assistant would, and the runs
//! are driven by the engine's own hooks.

use std::error::Error;
use std::fs;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::trouble_log;
use crate::engine::EngineEvent;
use crate::kit;
use crate::kit::templates::root_types_of;
use crate::notebook::decisions::{self, DecisionProposal};
use crate::roots;
use crate::store::corrections::{self, Correction};
use crate::store::{self, Directory};
use crate::team::api::room::Lane;
use crate::team::api::tests::codex_runs::{Fake, on_codex};
use crate::team::api::tests::tool_server::{
    Client, Config, PART_2, Run, Test, WORK, call, connect, opened, text,
};
use crate::team::assistants::{Ran, Task};
use crate::team::chat::{
    ChatAction, ChatDecision, ChatProposal, ChatProposalKind, Conversation, ConversationChange,
};
use crate::team::closing;
use crate::team::event::TeamEvent;
use crate::team::memory::{self, AgentLayer, TrayDecision, TrayKind};
use crate::team::review::ReadingRequest;
use crate::team::runs::{self, Lessons, MonitoredRun, Proposing};
use crate::team::tools::{self, Running, Vivarium};

const CONVERSATION: &str = "22222222-3333-4444-5555-666666666666";
const DECISION_FILE: &str = "notebook/decisions/la-barca-se-hunde.md";

fn work(run: &Run) -> Result<Directory, Box<dyn Error>> {
    Ok(Directory::open(&run.space.path().join(WORK))?)
}

fn read(run: &Run, relative: &str) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(run.space.path().join(relative))?)
}

/// A work that names the narrative kit, so it keeps plot decisions in its notebook.
fn narrative() -> Result<Run, Box<dyn Error>> {
    let run = opened()?;
    fs::write(
        run.space.path().join(WORK).join("index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n---\n",
    )?;
    Ok(run)
}

struct Chat {
    client: Client,
    server: Vivarium,
    _running: Running,
}

async fn chatting(run: &Run) -> Result<Chat, Box<dyn Error>> {
    let whole = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let types: Arc<[_]> = root_types_of(&run.space.path().join(WORK)).into();
    let server = whole
        .chatting_with(PART_2, "turn", types)
        .ok_or("no chat server")?;
    let running = tools::start(server.clone()).ok_or("no server")?;
    let config = Config {
        url: format!("http://{}/mcp", running.address),
        address: running.address,
        token: running.token.to_string(),
    };
    let client = connect(&config).await?;
    // A decision is proposed by whoever knows the ones there are.
    call(&client, "read_decisions", json!({})).await?;
    Ok(Chat {
        client,
        server,
        _running: running,
    })
}

fn barca(phrases: &[&str]) -> Value {
    json!({
        "title": "La barca se hunde",
        "decision": "La barca se hunde en el episodio 2.",
        "replaces": "La barca seguía a flote.",
        "retired_phrases": phrases,
        "why": "Lo decidió hablando con el equipo."
    })
}

/// Keeps the card in a conversation of the work, as the engine does when the reply ends.
fn kept_in_conversation(run: &Run, card: &ChatProposal) -> Test {
    conversation_with(run, &[serde_json::to_value(card)?])
}

fn conversation_with(run: &Run, cards: &[Value]) -> Test {
    let conversation = json!({
        "version": 1, "id": CONVERSATION, "title": "La barca", "updatedAt": "2026-12-19T10:00:00Z",
        "turns": [{
            "id": "turn", "branch": { "id": PART_2, "label": "Parte 2" }, "quote": null,
            "question": "¿Y si la barca se hunde?", "model": null, "reading": [], "answer": "Te dejo la decisión.",
            "stage": "done", "resetAt": null, "proposals": cards, "branchProposals": []
        }]
    });
    let folder = run.space.path().join(WORK).join(".vivarium/conversations");
    fs::create_dir_all(&folder)?;
    fs::write(
        folder.join(format!("{CONVERSATION}.json")),
        serde_json::to_string(&conversation)?,
    )?;
    Ok(())
}

async fn proposed_card(
    run: &Run,
    chat: &Chat,
    phrases: &[&str],
) -> Result<ChatProposal, Box<dyn Error>> {
    let said = call(&chat.client, "propose_decision", barca(phrases)).await?;
    assert_ne!(said.is_error, Some(true), "{}", text(&said));
    let card = chat.server.held_cards().pop().ok_or("no card")?;
    kept_in_conversation(run, &card)?;
    Ok(card)
}

#[tokio::test]
async fn the_chat_offers_a_decision_as_a_card_with_the_whole_entry_and_writes_nothing() -> Test {
    let run = narrative()?;
    let chat = chatting(&run).await?;
    let names: Vec<String> = chat
        .client
        .peer()
        .list_tools(None)
        .await?
        .tools
        .iter()
        .map(|tool| tool.name.to_string())
        .collect();
    assert!(names.contains(&"propose_decision".to_owned()));
    let refused = call(&chat.client, "propose_decision", barca(&[])).await?;
    assert_eq!(refused.is_error, Some(true), "no phrase, no decision");
    let card = proposed_card(&run, &chat, &["la barca a flote"]).await?;
    assert_eq!(card.kind, ChatProposalKind::Decision);
    assert_eq!(card.target, DECISION_FILE);
    assert!(
        card.replacement.starts_with("---\n"),
        "the card holds the whole file"
    );
    assert!(card.replacement.contains("la barca a flote"));
    assert!(!run.space.path().join(WORK).join(DECISION_FILE).exists());
    assert!(run.engine.plot_decisions(WORK)?.is_empty());
    Ok(())
}

/// The file the close makes from the same proposal, marked as the author's acceptance the same way.
fn closed_entry(run: &Run, made: &str) -> Result<String, Box<dyn Error>> {
    let config =
        kit::decisions(run.engine.kit_for(&run.space.path().join(WORK))).ok_or("no config")?;
    let types = root_types_of(&run.space.path().join(WORK));
    let kind = types
        .iter()
        .find(|kind| kind.id == config.decision_type)
        .ok_or("no type")?;
    let proposal: DecisionProposal = serde_json::from_value(barca(&["la barca a flote"]))?;
    // The close refuses a decision the work already holds: it is asked as if the file were not there yet.
    fs::remove_file(run.space.path().join(WORK).join(DECISION_FILE))?;
    let closed = decisions::proposed(
        &work(run)?,
        &config,
        kind,
        &proposal,
        ("2026-12-09T12:00:00Z", "ai:claude"),
    );
    fs::write(run.space.path().join(WORK).join(DECISION_FILE), made)?;
    Ok(roots::stamp_verified(&closed?.text, "2026-12-09T12:00:00Z"))
}

#[tokio::test]
async fn an_accepted_chat_decision_is_the_same_entry_a_close_records() -> Test {
    let run = narrative()?;
    let chat = chatting(&run).await?;
    let card = proposed_card(&run, &chat, &["la barca a flote"]).await?;
    let accept = ChatAction::Accept {
        shown: Box::new(card.clone()),
        replacement: card.replacement.clone(),
    };
    let conversation = run
        .engine
        .decide_chat(WORK, CONVERSATION, &card.id, accept)?;
    assert_eq!(
        conversation.turns[0].proposals[0].status,
        ChatDecision::Accepted
    );
    let made = read(&run, &format!("{WORK}/{DECISION_FILE}"))?;
    assert_eq!(made, closed_entry(&run, &made)?);
    its_phrase_is_watched(&run)
}

/// The work reads the decision as it reads the close's: listed, and its retired phrase found in a part.
fn its_phrase_is_watched(run: &Run) -> Test {
    let decisions = run.engine.plot_decisions(WORK)?;
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].retired_phrases, ["la barca a flote"]);
    let part = read(run, &format!("{WORK}/{PART_2}"))?;
    fs::write(
        run.space.path().join(WORK).join(PART_2),
        format!("{part}\nLa barca a flote esperaba en el muelle.\n"),
    )?;
    assert_eq!(
        run.engine.branch_retired(WORK, PART_2)?.len(),
        1,
        "its retired phrase is watched"
    );
    Ok(())
}

#[tokio::test]
async fn a_rejected_chat_decision_is_remembered_and_never_offered_again() -> Test {
    let run = narrative()?;
    let chat = chatting(&run).await?;
    let card = proposed_card(&run, &chat, &["la barca a flote"]).await?;
    let reject = ChatAction::Reject {
        reason: Some("La barca no se hunde: se la llevan".to_owned()),
    };
    run.engine
        .decide_chat(WORK, CONVERSATION, &card.id, reject)?;
    assert!(!run.space.path().join(WORK).join(DECISION_FILE).exists());
    rejection_logged(&run)?;
    listed_as_rejected(&chat).await?;
    let again = call(
        &chat.client,
        "propose_decision",
        barca(&["La barca a flote"]),
    )
    .await?;
    assert_eq!(
        again.is_error,
        Some(true),
        "a refused decision is not proposed again"
    );
    assert!(text(&again).contains("set this decision aside"));
    Ok(())
}

/// The decision journal says she rejected it, with her reason.
fn rejection_logged(run: &Run) -> Test {
    let journal = read(run, &format!("{WORK}/.vivarium/decisions.jsonl"))?;
    let line: Value = serde_json::from_str(journal.lines().last().ok_or("no line")?)?;
    assert_eq!(line["kind"], "rejectChatProposal");
    assert_eq!(line["reason"], "La barca no se hunde: se la llevan");
    Ok(())
}

/// read_decisions lists it as a chat proposal she rejected.
async fn listed_as_rejected(chat: &Chat) -> Test {
    let listed = text(&call(&chat.client, "read_decisions", json!({})).await?);
    let listed: Value = serde_json::from_str(&listed)?;
    let rejected = |one: &Value| one["decision"] == "rejected" && one["kind"] == "chat proposal";
    assert!(
        listed["decisions"]
            .as_array()
            .into_iter()
            .flatten()
            .any(rejected),
        "{listed}"
    );
    Ok(())
}

#[tokio::test]
async fn her_reason_and_her_words_on_a_card_are_kept_once_as_corrections() -> Test {
    let run = narrative()?;
    let chat = chatting(&run).await?;
    let card = proposed_card(&run, &chat, &["la barca a flote"]).await?;
    let reject = ChatAction::Reject {
        reason: Some("Prefiero decidirlo en el cierre".to_owned()),
    };
    run.engine
        .decide_chat(WORK, CONVERSATION, &card.id, reject)?;
    let (groups, ids) = memory::waiting_corrections(&work(&run)?);
    assert_eq!(ids, std::slice::from_ref(&card.id));
    assert_eq!(groups[0].label, "La barca se hunde");
    assert_eq!(
        groups[0].rejected[0].reason.as_deref(),
        Some("Prefiero decidirlo en el cierre")
    );
    assert_eq!(
        groups[0].rejected[0].proposed,
        agent_kept(&card.replacement)
    );
    Ok(())
}

fn agent_kept(text: &str) -> String {
    text.chars().take(400).collect()
}

async fn lessons_client(
    run: &Run,
    groups: Vec<closing::Group>,
) -> Result<(Client, Running), Box<dyn Error>> {
    let whole = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let write: runs::LessonsWriter = Box::new(|_| Ok(()));
    let server = runs::lessons_checking(whole, groups, write).ok_or("no server")?;
    let running = tools::start(server).ok_or("no server")?;
    let config = Config {
        url: format!("http://{}/mcp", running.address),
        address: running.address,
        token: running.token.to_string(),
    };
    Ok((connect(&config).await?, running))
}

#[tokio::test]
async fn the_preference_run_reads_her_corrections_with_her_reason_and_her_words() -> Test {
    let run = narrative()?;
    let work = work(&run)?;
    {
        let mut state = run.engine.state();
        corrections::keep(
            &mut state.store,
            &work,
            &Correction {
                at: "2026-12-19T10:00:00Z",
                id: "c1",
                kind: "comment",
                label: "voz",
                part: Some(PART_2),
                quote: "Cuando la campana dio las diez",
                proposed: "Al sonar la campana",
                kept: Some("Cuando sonó la campana"),
                reason: None,
            },
        );
    }
    let (groups, _) = memory::waiting_corrections(&work);
    let (client, _running) = lessons_client(&run, groups).await?;
    let read = text(&call(&client, "read_rejections", json!({})).await?);
    for wanted in ["voz", "Al sonar la campana", "Cuando sonó la campana"] {
        assert!(read.contains(wanted), "{wanted} in {read}");
    }
    Ok(())
}

fn preference() -> runs::Preference {
    runs::Preference {
        label: "voz".to_owned(),
        rule: "Prefiere los verbos de acción a los sustantivos.".to_owned(),
        before: "Al sonar la campana".to_owned(),
        after: "Cuando sonó la campana".to_owned(),
        scene: None,
    }
}

/// The run that read her corrections proposes a rule, through the writer the engine gives it.
fn proposed_rule(run: &Run, times: usize) -> Test {
    let write = run.engine.tray_writer(
        &work(run)?,
        "Correcciones en tidewater".to_owned(),
        Ran::chosen(Model::Claude),
        Proposing::default(),
    );
    for _ in 0..times {
        write(preference())?;
    }
    Ok(())
}

/// What her preferences and the layer's outcomes say once she accepted the rule with her words.
fn written_with_her_words(run: &Run, edited: &str) -> Test {
    let rules = read(run, "voice/preferences.md")?;
    for line in [
        format!("## {edited}"),
        "- Antes: «Al sonar la campana»".to_owned(),
        "- Después: «Cuando sonó la campana»".to_owned(),
        "- Origen: Correcciones en tidewater".to_owned(),
    ] {
        assert!(rules.contains(&line), "{line} in {rules}");
    }
    let outcomes = read(run, ".vivarium/agent/outcomes.jsonl")?;
    for said in ["\"kind\":\"preference\"", "\"outcome\":\"edited\""] {
        assert!(outcomes.contains(said), "{said}");
    }
    Ok(())
}

#[test]
fn a_rule_the_run_proposes_waits_in_her_tray_and_is_written_only_when_she_accepts() -> Test {
    let run = narrative()?;
    proposed_rule(&run, 1)?;
    assert!(proposed_rule(&run, 1).is_err(), "it already waits");
    let items = run.engine.tray(Some(WORK))?;
    assert_eq!(items.len(), 1, "the same rule waits once");
    let item = &items[0];
    assert_eq!(
        (item.kind, item.layer),
        (TrayKind::Preference, AgentLayer::Space)
    );
    assert_eq!(
        item.text,
        "Prefiere los verbos de acción a los sustantivos."
    );
    let example = item.example.clone().ok_or("no example")?;
    assert_eq!(
        (example.before.as_str(), example.after.as_str()),
        ("Al sonar la campana", "Cuando sonó la campana")
    );
    assert!(
        !run.space.path().join("voice/preferences.md").exists(),
        "nothing is written before she decides"
    );
    let edited = "Prefiere los verbos a los sustantivos en las escenas de acción.";
    let left = run.engine.decide_tray(
        Some(WORK),
        &item.id,
        TrayDecision::Accept {
            edited: Some(edited.to_owned()),
        },
    )?;
    assert!(left.is_empty());
    written_with_her_words(&run, edited)
}

#[test]
fn a_rule_she_rejects_in_the_tray_writes_nothing_to_her_preferences() -> Test {
    let run = narrative()?;
    proposed_rule(&run, 1)?;
    let id = run.engine.tray(Some(WORK))?[0].id.clone();
    run.engine
        .decide_tray(Some(WORK), &id, TrayDecision::Reject)?;
    assert!(run.engine.tray(Some(WORK))?.is_empty());
    assert!(!run.space.path().join("voice/preferences.md").exists());
    Ok(())
}

#[test]
fn a_preference_run_asked_while_another_run_is_active_waits_and_starts_when_it_ends() -> Test {
    let run = narrative()?;
    let filling = lock(&run.engine.server).runs.fill(CancellationToken::new());
    run.engine.ask_lessons(WORK, Lessons::Corrections);
    {
        let server = lock(&run.engine.server);
        assert_eq!(
            server.queue.waiting(),
            [(WORK.to_owned(), Lessons::Corrections)]
        );
        assert!(
            server.runs.of(&Lane::Lessons).is_none(),
            "nothing starts beside the active run"
        );
    }
    drop(filling);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !lock(&run.engine.server).queue.waiting().is_empty() && std::time::Instant::now() < until
    {
        runs::wait_for_a_run_to_end(std::time::Duration::from_millis(50));
    }
    assert!(
        lock(&run.engine.server).queue.waiting().is_empty(),
        "the run that waited was started once nothing ran"
    );
    Ok(())
}

/// The save of a conversation takes its file aside for an instant: the conversation is there all the same.
#[test]
fn a_session_that_ends_while_its_conversation_is_being_saved_ends_all_the_same() -> Test {
    let run = narrative()?;
    conversation_with(&run, &[])?;
    let engine = run.engine.clone();
    let (tell, ended) = std::sync::mpsc::channel();
    store::on_aside_read(Some(Box::new(move |aside: &std::path::Path| {
        if aside.to_string_lossy().contains(CONVERSATION) {
            let (engine, tell) = (engine.clone(), tell.clone());
            std::thread::spawn(move || tell.send(engine.end_session(WORK, CONVERSATION, false)));
            std::thread::sleep(Duration::from_millis(200));
        }
    })));
    let saved = renamed(&run, "La barca de Nora");
    store::on_aside_read(None);
    saved?;
    assert!(
        ended.recv_timeout(Duration::from_secs(20))?,
        "the conversation was there to end"
    );
    Ok(())
}

#[test]
fn a_session_ended_at_quit_is_in_the_journal_and_what_it_left_is_offered_at_the_next_opening()
-> Test {
    let run = narrative()?;
    conversation_with(&run, &[])?;
    proposed_rule(&run, 1)?;
    run.engine.end_session(WORK, CONVERSATION, false);
    let journal = read(
        &run,
        &format!("{WORK}/.vivarium/agent/journal/2026-12-09.md"),
    )?;
    for said in ["session end", CONVERSATION] {
        assert!(journal.contains(said), "{said} in {journal}");
    }
    assert!(
        offers(&run).is_empty(),
        "the app was quitting: nobody to tell"
    );
    reopened(&run)?;
    assert_eq!(offers(&run), [1]);
    reopened(&run)?;
    assert!(offers(&run).is_empty(), "what was offered is offered once");
    Ok(())
}

fn offers(run: &Run) -> Vec<u32> {
    run.events
        .try_iter()
        .filter_map(|event| match event {
            EngineEvent::Team(TeamEvent::TrayOffered(offer)) => Some(offer.count),
            _ => None,
        })
        .collect()
}

fn reopened(run: &Run) -> Test {
    run.engine.close_work();
    run.engine.open_work(WORK)?;
    run.engine.serve_work(WORK);
    Ok(())
}

pub(crate) fn keep_versions(run: &Run) -> Test {
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"]] {
        let done = std::process::Command::new("git")
            .args(args)
            .current_dir(run.space.path())
            .status()?;
        assert!(done.success());
    }
    Ok(())
}

/// A path, a name or anything but a conversation's id deletes nothing.
fn nothing_but_a_conversation_id_is_deleted(run: &Run) {
    for bad in [
        "../index",
        "not-a-conversation",
        "22222222-3333-4444-5555-66666666666/",
    ] {
        assert!(run.engine.delete_conversation(WORK, bad).is_err(), "{bad}");
    }
}

/// The conversation is no longer there, and the versions list it among the files removed.
fn gone_and_kept(run: &Run) -> Test {
    assert!(!conversation_file(run).exists());
    assert!(run.engine.conversations(WORK)?.is_empty());
    let removed = store::removed_under(run.space.path(), WORK).ok_or("no history")?;
    let name = format!("{CONVERSATION}.json");
    assert!(
        removed.iter().any(|one| one.path.ends_with(&name)),
        "the versions keep what it was"
    );
    Ok(())
}

fn conversation_file(run: &Run) -> std::path::PathBuf {
    run.space
        .path()
        .join(WORK)
        .join(format!(".vivarium/conversations/{CONVERSATION}.json"))
}

#[test]
fn a_deleted_conversation_goes_through_the_store_stays_in_the_versions_and_can_be_taken_back()
-> Test {
    let run = narrative()?;
    conversation_with(&run, &[])?;
    keep_versions(&run)?;
    let saved = fs::read(conversation_file(&run))?;
    nothing_but_a_conversation_id_is_deleted(&run);
    run.engine.delete_conversation(WORK, CONVERSATION)?;
    gone_and_kept(&run)?;
    run.engine.restore_conversation(WORK, CONVERSATION)?;
    assert_eq!(
        fs::read(conversation_file(&run))?,
        saved,
        "the same bytes come back"
    );
    assert!(
        run.engine.restore_conversation(WORK, CONVERSATION).is_err(),
        "taken back once"
    );
    run.engine.delete_conversation(WORK, CONVERSATION)?;
    assert!(!conversation_file(&run).exists());
    Ok(())
}

fn renamed(run: &Run, title: &str) -> Result<Conversation, EngineError> {
    let title = title.to_owned();
    run.engine
        .change_conversation(WORK, CONVERSATION, ConversationChange::Rename { title })
}

#[test]
fn a_conversation_takes_a_name_and_stays_on_top_with_all_else_as_it_was() -> Test {
    let run = narrative()?;
    conversation_with(&run, &[])?;
    let file = conversation_file(&run);
    let mut before: Value = serde_json::from_slice(&fs::read(&file)?)?;
    before["later"] = json!("a field of another version");
    fs::write(&file, before.to_string())?;
    let kept = renamed(&run, "  El plan \n de la campana ")?;
    assert_eq!(kept.title, "El plan de la campana", "on one line");
    let pin = ConversationChange::Pin { pinned: true };
    assert!(
        run.engine
            .change_conversation(WORK, CONVERSATION, pin)?
            .pinned
    );
    before["title"] = json!("El plan de la campana");
    before["pinned"] = json!(true);
    let after: Value = serde_json::from_slice(&fs::read(&file)?)?;
    assert_eq!(
        after, before,
        "its turns, its day and what it does not know stay"
    );
    Ok(())
}

#[test]
fn a_conversation_takes_no_empty_name_and_no_other_file_is_one() -> Test {
    let run = narrative()?;
    conversation_with(&run, &[])?;
    let saved = fs::read(conversation_file(&run))?;
    for bad in ["", "  \n ", &"n".repeat(121)] {
        assert!(renamed(&run, bad).is_err(), "{bad:?}");
    }
    assert_eq!(fs::read(conversation_file(&run))?, saved);
    for bad in ["../index", "22222222-3333-4444-5555-666666666667"] {
        let pin = ConversationChange::Pin { pinned: true };
        assert!(run.engine.change_conversation(WORK, bad, pin).is_err());
    }
    Ok(())
}

#[test]
fn a_conversation_is_not_deleted_in_a_space_that_keeps_no_versions() -> Test {
    let run = narrative()?;
    conversation_with(&run, &[])?;
    assert!(run.engine.delete_conversation(WORK, CONVERSATION).is_err());
    assert!(conversation_file(&run).exists());
    Ok(())
}

// ── What the review of round 8 asked: the background run makes way, proposes once, undo holds, one decision ──

/// A preference run in progress over her corrections, as the queue keeps it, and the flag of its proposals.
fn preference_run_in_progress(run: &Run) -> std::sync::Arc<std::sync::atomic::AtomicBool> {
    let mut server = lock(&run.engine.server);
    server
        .runs
        .keep(Lane::Lessons, MonitoredRun::in_progress_for_test());
    server.queue.running_for_test(WORK, Lessons::Corrections)
}

/// The preference run stepped aside and waits again, once.
fn stepped_aside(run: &Run) {
    let server = lock(&run.engine.server);
    assert!(
        server.runs.of(&Lane::Lessons).is_none(),
        "the preference run stepped aside"
    );
    assert_eq!(
        server.queue.waiting(),
        [(WORK.to_owned(), Lessons::Corrections)],
        "and waits to run again"
    );
}

#[test]
fn a_check_or_a_close_she_starts_is_never_refused_because_a_preference_run_is_in_progress() -> Test
{
    let run = narrative()?;
    let open = run.engine.open_branch(WORK, PART_2)?;
    preference_run_in_progress(&run);
    // A check over a revision that is no longer open stops at that revision, past the check of other runs.
    let checked = run.engine.start_readings(
        WORK.to_owned(),
        PART_2.to_owned(),
        ReadingRequest {
            readings: vec!["story".to_owned()],
            revision: format!("{}x", open.revision),
            selection: None,
            model: None,
        },
        true,
    );
    let said = format!("{checked:?}");
    assert!(
        said.contains("the checked revision is no longer open"),
        "{said}"
    );
    stepped_aside(&run);
    preference_run_in_progress(&run);
    // A close of a part that cannot close stops at the part, past the check of other runs.
    let closed = format!("{:?}", run.engine.run_cycle_close(WORK, "branches/none.md"));
    assert!(closed.contains("no longer available"), "{closed}");
    stepped_aside(&run);
    Ok(())
}

#[test]
fn a_preference_run_that_already_proposed_is_not_run_again_over_the_same_corrections() -> Test {
    let run = narrative()?;
    let work = work(&run)?;
    keep_a_correction(&run, "c1")?;
    let proposed = preference_run_in_progress(&run);
    let (_, read) = memory::waiting_corrections(&work);
    let write = run.engine.tray_writer(
        &work,
        "Correcciones en tidewater".to_owned(),
        Ran::chosen(Model::Claude),
        Proposing {
            proposed: proposed.clone(),
            read,
        },
    );
    write(preference())?;
    assert!(proposed.load(std::sync::atomic::Ordering::Acquire));
    assert!(
        memory::waiting_corrections(&work).1.is_empty(),
        "what it read is read"
    );
    let server = run.engine.room_for_a_run()?;
    assert!(server.runs.of(&Lane::Lessons).is_none());
    assert!(server.queue.waiting().is_empty(), "it is not run again");
    Ok(())
}

#[test]
fn no_other_preference_run_takes_the_turn_of_what_one_made_way_for() -> Test {
    let run = narrative()?;
    preference_run_in_progress(&run);
    // What she starts told it to stop, and has not looked again since it ended.
    lock(&run.engine.server).stop_lessons();
    let other = Lessons::Close {
        branch: PART_2.to_owned(),
        groups: Vec::new(),
    };
    run.engine.ask_lessons(WORK, other.clone());
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert_eq!(
        lock(&run.engine.server).queue.waiting(),
        [(WORK.to_owned(), other.clone())]
    );
    let server = run.engine.room_for_a_run()?;
    assert_eq!(
        server.queue.waiting(),
        [
            (WORK.to_owned(), Lessons::Corrections),
            (WORK.to_owned(), other)
        ],
        "and it waits in its turn again"
    );
    Ok(())
}

/// Has a preference run read what she turned down with `label` when she closed a part, until it ends. It proposes nothing.
fn read_to_its_end(run: &Run, label: &str) -> Test {
    let rejected = vec![closing::Rejection {
        proposed: "Al sonar la campana".to_owned(),
        ..closing::Rejection::default()
    }];
    let label = label.to_owned();
    let lessons = Lessons::Close {
        branch: PART_2.to_owned(),
        groups: vec![closing::Group { label, rejected }],
    };
    run.engine.ask_lessons(WORK, lessons);
    let until = Instant::now() + Duration::from_secs(60);
    while Instant::now() < until {
        let server = lock(&run.engine.server);
        assert_eq!(server.queue.waiting(), [], "it started at once");
        if !(server.runs.active() || server.runs.ending()) {
            return Ok(());
        }
        drop(server);
        std::thread::sleep(Duration::from_millis(5));
    }
    Err("the preference run did not end".into())
}

/// The space's work with its preference runs on a `codex` that asks nothing and proposes nothing.
fn reading_nothing() -> Result<(Run, Fake), Box<dyn Error>> {
    let run = narrative()?;
    on_codex(&run.engine, &[Task::Light])?;
    let fake = Fake::new(&run.engine)?;
    Ok((run, fake))
}

#[test]
fn a_preference_run_that_ended_is_not_run_again_when_she_starts_something() -> Test {
    let (run, _fake) = reading_nothing()?;
    read_to_its_end(&run, "voz")?;
    let server = run.engine.room_for_a_run()?;
    assert_eq!(server.queue.waiting(), [], "it made way for nothing");
    Ok(())
}

#[test]
fn a_preference_run_does_not_wait_for_one_that_ended_before_it() -> Test {
    let (run, _fake) = reading_nothing()?;
    read_to_its_end(&run, "voz")?;
    read_to_its_end(&run, "ritmo")
}

/// The save of a correction takes the file of all of them aside for an instant: the ones there were are read all the same.
#[test]
fn corrections_asked_about_while_another_is_being_saved_are_read() -> Test {
    let (run, _fake) = reading_nothing()?;
    keep_a_correction(&run, "first")?;
    let engine = run.engine.clone();
    let (tell, reads) = std::sync::mpsc::channel();
    store::on_aside_read(Some(Box::new(move |aside: &std::path::Path| {
        if aside.to_string_lossy().contains("corrections.jsonl") {
            let (engine, tell) = (engine.clone(), tell.clone());
            std::thread::spawn(move || {
                engine.ask_lessons(WORK, Lessons::Corrections);
                tell.send(lock(&engine.server).runs.of(&Lane::Lessons).is_some())
            });
            std::thread::sleep(Duration::from_millis(200));
        }
    })));
    keep_a_correction(&run, "second")?;
    store::on_aside_read(None);
    assert!(
        reads.recv_timeout(Duration::from_secs(20))?,
        "there were corrections to read"
    );
    Ok(())
}

/// Nobody waits for a preference run, so one that cannot start is written in the record of errors.
#[test]
fn a_preference_run_that_cannot_start_is_written_in_the_record_of_errors() -> Test {
    let (run, _fake) = reading_nothing()?;
    keep_a_correction(&run, "first")?;
    lock(&run.engine.server).vivarium = None;

    run.engine.ask_lessons(WORK, Lessons::Corrections);

    let said = trouble_log::heard();
    assert!(
        said.iter().any(|line| line.contains("lessons-not-started")),
        "{said:?}"
    );
    Ok(())
}

/// Kept as a save of the author does it, with the files of the work held.
fn keep_a_correction(run: &Run, id: &str) -> Result<(), EngineError> {
    let mut hold = run.engine.hold(WORK)?;
    let (state, work) = hold.parts();
    corrections::keep(
        &mut state.store,
        work,
        &Correction {
            at: "2026-12-19T10:00:00Z",
            id,
            kind: "comment",
            label: "voz",
            part: Some(PART_2),
            quote: "Cuando la campana dio las diez",
            proposed: "Al sonar la campana",
            kept: Some("Cuando sonó la campana"),
            reason: None,
        },
    );
    Ok(())
}

#[test]
fn a_deshacer_that_failed_can_be_pressed_again() -> Test {
    let run = narrative()?;
    conversation_with(&run, &[])?;
    keep_versions(&run)?;
    let saved = fs::read(conversation_file(&run))?;
    run.engine.delete_conversation(WORK, CONVERSATION)?;
    fs::write(conversation_file(&run), "{}")?;
    assert!(run.engine.restore_conversation(WORK, CONVERSATION).is_err());
    fs::remove_file(conversation_file(&run))?;
    run.engine.restore_conversation(WORK, CONVERSATION)?;
    assert_eq!(fs::read(conversation_file(&run))?, saved);
    Ok(())
}

#[tokio::test]
async fn a_decision_waiting_in_another_conversation_is_not_offered_again() -> Test {
    let run = narrative()?;
    let chat = chatting(&run).await?;
    proposed_card(&run, &chat, &["la barca a flote"]).await?;
    let other = chatting(&run).await?;
    let mut again = barca(&["La barca a flote"]);
    again["title"] = json!("Otra vez la barca");
    let said = call(&other.client, "propose_decision", again).await?;
    assert_eq!(said.is_error, Some(true), "{}", text(&said));
    assert!(text(&said).contains("already waiting"));
    Ok(())
}

#[tokio::test]
async fn a_decision_the_work_recorded_meanwhile_is_not_accepted_twice() -> Test {
    let run = narrative()?;
    let chat = chatting(&run).await?;
    let card = proposed_card(&run, &chat, &["la barca a flote"]).await?;
    // A close records the same decision while the card waits.
    let notebook = run.space.path().join(WORK).join("notebook/decisions");
    fs::create_dir_all(&notebook)?;
    fs::write(
        notebook.join("barca.md"),
        "---\ntype: Decision\ntitle: La barca\nx-vivarium-decision: Se hunde.\nx-vivarium-retired-phrases:\n  - la barca a flote\nx-vivarium-state: decidida\n---\n",
    )?;
    let accept = ChatAction::Accept {
        shown: Box::new(card.clone()),
        replacement: card.replacement.clone(),
    };
    let refused = run.engine.decide_chat(WORK, CONVERSATION, &card.id, accept);
    assert!(
        format!("{refused:?}").contains("already records this decision"),
        "{refused:?}"
    );
    assert!(!run.space.path().join(WORK).join(DECISION_FILE).exists());
    assert_eq!(run.engine.plot_decisions(WORK)?.len(), 1);
    Ok(())
}
