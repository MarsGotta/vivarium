//! Which tool does a task while Codex, which it was given to, is away; who signs what the tasks leave and
//! what the journal says of them. No model is asked anything: `codex` and `claude` are the scripts of the
//! run's PATH.

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::base::assistants::{Connected, Model};
use crate::base::error::EngineError;
use crate::base::locks;
use crate::engine::{Engine, EngineEvent};
use crate::roots::api::tests::relation_scenes;
use crate::store::{Directory, Moment};
use crate::story::presence::PresenceScope;
use crate::team::api::tests::codex_runs::{Fake, PART_1, on_codex};
use crate::team::api::tests::tool_server::{PART_2, Run, Test, WORK, started};
use crate::team::assistants::{Ran, Task};
use crate::team::chat::ChatRequest;
use crate::team::drafts::DraftAction;
use crate::team::event::TeamEvent;
use crate::team::memory::{self, TrayDecision};
use crate::team::payload::{
    CloseDecision, ConsistencyProvider, ReviewProgress, ReviewStage, SameModelReason,
};
use crate::team::review::{ReadingRequest, RunJournal, SecondReadingRequest, SecondReadingTrigger};
use crate::team::runs::{Preference, Proposing};
use crate::tree::api::tests::kits::becomes_verse;
use crate::tree::draft::TreeDraft;
use crate::voice::preferences::PreferenceEdit;
use crate::writing::api::tests::support::{ask_in, paragraph_edit, while_git_waits};

/// A `claude` with a session. In a run with tools it makes the same calls the fake `codex` does; in a turn
/// with none it prints the answer it was given, unless the shape names its draft, which the real one refuses.
/// It does not stay for a conversation, which is then answered turn by turn.
const CONNECTED_CLAUDE: &str = r#"#!/bin/sh
here=${0%/*}
if [ "$1" = --version ]; then echo '9.9.9 (Claude Code)'; exit 0; fi
if [ "$1" = auth ]; then echo '{"loggedIn":true,"authMethod":"claude.ai"}'; exit 0; fi
case "$*" in *'--input-format stream-json'*) exit 1;; esac
/bin/cat > "$here/claude-prompt"
url=
for a; do
  case "$a" in *'"$schema"'*) echo 'Error: --json-schema is not a valid JSON Schema' >&2; exit 1;; esac
  case "$a" in *'"url":"'*) url=$(printf %s "$a" | /usr/bin/sed 's/.*"url":"\([^"]*\)".*/\1/');; esac
done
if [ -z "$url" ]; then /bin/cat "$here/reply"; exit 0; fi
session=
post() {
  /usr/bin/curl -sS -m 20 -D "$here/headers" -H "Authorization: Bearer $VIVARIUM_MCP_TOKEN" \
    -H 'Accept: application/json, text/event-stream' -H 'Content-Type: application/json' \
    -H "mcp-session-id: $session" -H 'mcp-protocol-version: 2025-06-18' -d "$1" "$url"
}
echo '{"type":"system","subtype":"init","model":"claude-test-model","mcp_servers":[{"name":"vivarium","status":"connected"}],"tools":[]}'
post '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"claude","version":"1"}}}' > /dev/null
session=$(/usr/bin/sed -n 's/^mcp-session-id: *//p' "$here/headers" | /usr/bin/tr -d '\r')
post '{"jsonrpc":"2.0","method":"notifications/initialized"}' > /dev/null
if [ -f "$here/call" ]; then while IFS= read -r line || [ -n "$line" ]; do post "$line" > "$here/called"; done < "$here/call"; fi
echo '{"type":"result","subtype":"success","is_error":false}'
"#;

/// The space's test work, with `task` on Codex and the fakes in place: only Codex has a session or, with
/// `away`, only Claude Code does.
fn space(task: Task, away: bool) -> Result<(Run, Fake), Box<dyn std::error::Error>> {
    let run = started()?;
    fs::write(
        run.space.path().join(WORK).join("index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: serial\n---\n",
    )?;
    run.open_work()?;
    on_codex(&run.engine, &[task])?;
    let fake = Fake::new(&run.engine)?;
    if away {
        fake.set("status", "Not logged in\n")?;
        fake.set("claude", CONNECTED_CLAUDE)?;
    }
    Ok((run, fake))
}

/// Has the run read with one of Vivarium's tools and then propose with another.
fn reads_and_proposes(fake: &Fake, read: &str, (propose, arguments): (&str, &Value)) -> Test {
    let call = |tool: &str, arguments: &Value| {
        json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call",
            "params": { "name": tool, "arguments": arguments } })
    };
    let calls = [call(read, &json!({})), call(propose, arguments)];
    fake.set("call", &calls.map(|call| format!("{call}\n")).concat())?;
    Ok(())
}

fn closed(away: bool) -> Result<(Run, Fake), Box<dyn std::error::Error>> {
    let (run, fake) = space(Task::Close, away)?;
    let change = json!({ "path": "where-we-are.md", "quote": "La marea sube y el faro sigue apagado.",
        "replacement": "La marea baja" });
    reads_and_proposes(&fake, "read_where_we_are", ("propose_change", &change))?;
    run.engine.open_branch(WORK, PART_1)?;
    assert_eq!(run.engine.run_cycle_close(WORK, PART_1)?, ReviewStage::Done);
    fake.called()?;
    Ok((run, fake))
}

fn signed(run: &Run) -> Result<Vec<Option<String>>, Box<dyn std::error::Error>> {
    let close = run.engine.cycle_close(WORK, PART_1)?;
    Ok(close.proposals.into_iter().map(|one| one.by).collect())
}

fn journal(run: &Run) -> Result<String, Box<dyn std::error::Error>> {
    let folder = run.space.path().join(WORK).join(".vivarium/agent/journal");
    let mut text = String::new();
    for entry in fs::read_dir(folder)? {
        text.push_str(&fs::read_to_string(entry?.path())?);
    }
    Ok(text)
}

#[test]
fn what_claude_proposes_for_an_away_codex_is_signed_by_claude() -> Test {
    let (run, _fake) = closed(true)?;
    assert_eq!(signed(&run)?, [Some("Claude".to_owned())]);
    let written = journal(&run)?;
    assert!(written.contains("· close\n"), "{written}");
    assert!(written.contains("- AI: Claude Code\n"), "{written}");
    assert!(
        written.contains("- Model: claude-test-model\n"),
        "{written}"
    );
    Ok(())
}

#[test]
fn a_close_that_codex_did_is_signed_and_written_down_as_its_own() -> Test {
    let (run, _fake) = closed(false)?;
    assert_eq!(signed(&run)?, [Some("Codex".to_owned())]);
    let written = journal(&run)?;
    assert!(written.contains("- AI: Codex\n"), "{written}");
    assert!(!written.contains("- Model:"), "it reports none: {written}");
    Ok(())
}

/// What Claude Code prints for a turn that answers `answer` in the shape it was asked for.
fn result(answer: &str) -> String {
    format!(r#"{{"is_error":false,"structured_output":{answer}}}"#)
}

/// A turn of the conversation that starts a tree, as it has not said anything yet.
fn draft() -> Result<TreeDraft, serde_json::Error> {
    serde_json::from_value(json!({
        "id": "d1",
        "details": { "name": "Mareas", "kitId": "long-form-narrative", "form": "serial" },
        "zeed": { "premise": "", "centralProblem": "", "intention": "" },
        "turns": [], "roots": []
    }))
}

const TREE_ANSWER: &str = r#"{"answer":"¿Quién cuida el faro?","zeed":{"premise":"Un faro","centralProblem":"","intention":""},"roots":[]}"#;
const FILL_ANSWER: &str = r#"{"fields":[],"prose":"Cuida el faro."}"#;

/// What Codex prints for a turn whose last message is `answer`.
fn said(answer: &str) -> String {
    let message = json!({ "type": "item.completed",
        "item": { "type": "agent_message", "text": answer } });
    format!("{message}\n{}\n", r#"{"type":"turn.completed"}"#)
}

fn block_on<T>(work: impl Future<Output = T>) -> Result<T, std::io::Error> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    Ok(runtime.block_on(work))
}

/// Every object of a schema is closed and asks for all it names, as Codex's strict form wants.
fn strict(schema: &Value) -> bool {
    let own = schema["properties"].as_object().is_none_or(|properties| {
        schema["additionalProperties"] == false
            && schema["required"]
                .as_array()
                .is_some_and(|required| required.len() == properties.len())
    });
    let inner = match schema {
        Value::Object(map) => map.values().all(strict),
        Value::Array(items) => items.iter().all(strict),
        _ => true,
    };
    own && inner
}

fn held_to_its_shape(fake: &Fake) -> Test {
    let arguments = fake.read("arguments")?;
    assert!(!arguments.contains("mcp_servers"), "{arguments}");
    for flag in ["--ignore-user-config", "--ephemeral", "--output-schema"] {
        assert!(arguments.contains(flag), "{flag}: {arguments}");
    }
    let schema: Value = serde_json::from_str(&fake.read("schema")?)?;
    assert!(strict(&schema), "{schema}");
    Ok(())
}

#[test]
fn codex_takes_the_turn_of_a_new_tree() -> Test {
    let (run, fake) = space(Task::Chat, false)?;
    fake.set("events", &said(TREE_ANSWER))?;
    let reply = block_on(run.engine.discuss_tree(draft()?, "Un faro".to_owned()))??;
    assert_eq!(reply.answer, "¿Quién cuida el faro?");
    held_to_its_shape(&fake)?;
    assert!(!stood_in(&run), "Codex did it");
    Ok(())
}

fn stood_in(run: &Run) -> bool {
    run.events
        .try_iter()
        .any(|event| matches!(event, EngineEvent::Team(TeamEvent::ClaudeStandsIn)))
}

#[test]
fn codex_fills_a_root() -> Test {
    let (run, fake) = space(Task::Chat, false)?;
    fake.set("events", &said(FILL_ANSWER))?;
    let fill = block_on(run.engine.fill_root(WORK, "Character", "Iris"))??;
    assert_eq!(fill.prose, "Cuida el faro.");
    held_to_its_shape(&fake)?;
    let written = journal(&run)?;
    assert!(written.contains("· root fill\n"), "{written}");
    assert!(written.contains("- AI: Codex\n"), "{written}");
    Ok(())
}

/// Has a turn wait for its answer until `stop` ends it, and gives back what came of it.
fn stopped<T: Send + 'static>(
    (run, fake): &(Run, Fake),
    turn: impl FnOnce(Engine) -> T + Send + 'static,
    stop: impl FnOnce(&Engine),
) -> Result<T, Box<dyn std::error::Error>> {
    fake.set("events", "")?;
    fake.set("wait", "")?;
    let engine = run.engine.clone();
    let turn = std::thread::spawn(move || turn(engine));
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while fake.read("arguments").is_err() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    stop(&run.engine);
    let came_to = turn.join().map_err(|_| "the turn panicked")?;
    assert!(
        until > std::time::Instant::now(),
        "it did not wait for the tool"
    );
    Ok(came_to)
}

/// What she does that ends a fill.
type End = fn(&Engine);

/// Stopping a fill ends it, so that the next one can start; so does leaving the work it is for.
#[test]
fn a_fill_ends_when_she_stops_it_and_when_she_leaves_the_work() -> Test {
    let ends: [(&str, End); 3] = [
        ("stopping it", Engine::stop_fill),
        ("leaving the work", Engine::close_work),
        ("opening another space", |engine| {
            engine.open_space(Path::new("/none"));
        }),
    ];
    for (what, end) in ends {
        let space = space(Task::Chat, false)?;
        let fill = |engine: Engine| block_on(engine.fill_root(WORK, "Character", "Iris"));
        assert!(stopped(&space, fill, end)??.is_err(), "{what}");
    }
    Ok(())
}

/// Serving the work anew does not make room beside a fill that is still under way.
#[test]
fn a_fill_keeps_its_place_when_the_work_is_served_anew() -> Test {
    let space = space(Task::Chat, false)?;
    let fill = |engine: Engine| block_on(engine.fill_root(WORK, "Character", "Iris"));
    let served_anew = |engine: &Engine| {
        assert!(engine.open_work(WORK).is_ok());
        engine.serve_work(WORK);
        let room = engine.will_have_room();
        engine.stop_fill();
        assert!(matches!(room, Err(EngineError::Busy)), "{room:?}");
    };
    assert!(stopped(&space, fill, served_anew)??.is_err());
    Ok(())
}

#[test]
fn a_turn_about_a_new_tree_she_stops_ends_and_the_next_one_is_answered() -> Test {
    let space = space(Task::Chat, false)?;
    let asked = draft()?;
    let turn = |engine: Engine| block_on(engine.discuss_tree(asked, "Un faro".to_owned()));
    assert!(stopped(&space, turn, Engine::stop_tree_reply)??.is_err());
    let (run, _) = space;
    let fake = Fake::new(&run.engine)?;
    fake.set("events", &said(TREE_ANSWER))?;
    let reply = block_on(run.engine.discuss_tree(draft()?, "Un faro".to_owned()))??;
    assert_eq!(reply.answer, "¿Quién cuida el faro?");
    Ok(())
}

#[test]
fn parar_on_the_mac_leaves_the_turn_a_phone_asked_for() -> Test {
    let (run, fake) = space(Task::Chat, false)?;
    fake.set("events", "")?;
    fake.set("wait", "")?;
    let engine = run.engine.clone();
    let asked = draft()?;
    let turn = std::thread::spawn(move || engine.phone_discuss_tree(asked, "Un faro".to_owned()));
    let until = std::time::Instant::now() + Duration::from_secs(30);
    while fake.read("arguments").is_err() && std::time::Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    run.engine.stop_tree_reply();
    std::thread::sleep(Duration::from_secs(2));
    assert!(!turn.is_finished(), "the phone still waits for its answer");
    // Quitting stops it like any other.
    run.engine.programs.stop();
    turn.join().map_err(|_| "the turn panicked")?;
    Ok(())
}

#[test]
fn claude_takes_the_turn_of_a_new_tree_while_codex_is_away() -> Test {
    let (run, fake) = space(Task::Chat, true)?;
    let root = r#"{"answer":"Bien.","zeed":{"premise":"","centralProblem":"","intention":""},"roots":[{"typeId":"Character","name":"Iris","description":"Farera","by":"ai:codex"}]}"#;
    fake.set("reply", &result(root))?;
    let reply = block_on(run.engine.discuss_tree(draft()?, "Iris".to_owned()))??;
    let by: Vec<_> = reply.roots.iter().map(|one| one.by.as_deref()).collect();
    assert_eq!(by, [Some("ai:claude")], "who answered, whatever it says");
    assert!(stood_in(&run), "she is told");
    fake.set("reply", &result(TREE_ANSWER))?;
    let reply = block_on(run.engine.discuss_tree(draft()?, "Un faro".to_owned()))??;
    assert_eq!(reply.answer, "¿Quién cuida el faro?");
    Ok(())
}

#[test]
fn claude_fills_a_root_while_codex_is_away() -> Test {
    let (run, fake) = space(Task::Chat, true)?;
    fake.set("reply", &result(FILL_ANSWER))?;
    let fill = block_on(run.engine.fill_root(WORK, "Character", "Iris"))??;
    assert_eq!(fill.prose, "Cuida el faro.");
    Ok(())
}

fn rule(text: &str) -> Preference {
    Preference {
        label: "voz".to_owned(),
        rule: text.to_owned(),
        before: "Al sonar".to_owned(),
        after: "Cuando sonó".to_owned(),
        scene: None,
    }
}

/// The run of her preferences is told what she has, what waits and what she turned down, and none of them
/// is taken again, however it is punctuated.
#[test]
fn a_rule_she_has_has_waiting_or_declined_is_not_proposed_again() -> Test {
    let run = started()?;
    run.open_work()?;
    let edit = PreferenceEdit {
        rule: "Sin adverbios en mente.".to_owned(),
        scene: String::new(),
        before: String::new(),
        after: String::new(),
    };
    run.engine.add_preference(&edit)?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    let ran = Ran::chosen(Model::Claude);
    let write = run
        .engine
        .tray_writer(&work, "Cierre".to_owned(), ran, Proposing::default());
    assert!(
        write(rule("«Sin adverbios en mente»")).is_err(),
        "she has it"
    );
    write(rule("Diálogos cortos."))?;
    assert!(write(rule("diálogos cortos")).is_err(), "it waits");
    write(rule("Nada de gerundios."))?;
    let waiting = run.engine.tray(Some(WORK))?;
    let declined = waiting
        .iter()
        .find(|item| item.text == "Nada de gerundios.")
        .ok_or("not waiting")?;
    run.engine
        .decide_tray(Some(WORK), &declined.id, TrayDecision::Reject)?;
    assert!(write(rule("Nada de gerundios")).is_err(), "she declined it");
    let known = memory::known_rules(&work);
    assert_eq!(known.has, ["Sin adverbios en mente."]);
    assert_eq!(known.waiting, ["Diálogos cortos."]);
    assert_eq!(known.declined, ["Nada de gerundios."]);
    Ok(())
}

/// The log of her readings says which tool made each one.
#[test]
fn the_log_of_a_reading_names_the_tool() -> Test {
    let run = started()?;
    run.open_work()?;
    run.engine.open_branch(WORK, PART_1)?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    let journal: RunJournal = std::sync::Arc::new(|_, _, _| {});
    let note = run.engine.reading_note(
        (&work, PART_1),
        "story".to_owned(),
        vec!["a".to_owned()],
        journal,
    );
    note(ReviewStage::Done, 1, &Ran::chosen(Model::Codex));
    let log = fs::read_to_string(
        run.space
            .path()
            .join(WORK)
            .join(".vivarium/decisions.jsonl"),
    )?;
    assert!(log.contains(r#""tool":"codex""#), "{log}");
    Ok(())
}

/// A check of presence leaves a line like any other task.
#[test]
fn a_presence_check_is_written_down() -> Test {
    let (space, engine) = relation_scenes::tidewater(
        "Nora Vance abrió la puerta.\n",
        "Iris Calloway miró el mar.\n",
    )?;
    on_codex(&engine, &[Task::Presence])?;
    let _fake = Fake::new(&engine)?;
    let part = PresenceScope::Part {
        branch: PART_2.to_owned(),
    };
    let work = crate::roots::api::tests::relation_scenes::WORK;
    assert_eq!(engine.check_presence(work, &part)?, ReviewStage::Done);
    let folder = space.path().join(work).join(".vivarium/agent/journal");
    let mut written = String::new();
    for entry in fs::read_dir(folder)? {
        written.push_str(&fs::read_to_string(entry?.path())?);
    }
    assert!(written.contains("· presence\n"), "{written}");
    assert!(written.contains("- AI: Codex\n"), "{written}");
    Ok(())
}

#[test]
fn a_draft_is_written_down_with_the_model_that_wrote_it() -> Test {
    // The draft is Claude's, as it is until she chooses another.
    let (run, _fake) = space(Task::Presence, true)?;
    let view = run.engine.open_branch(WORK, PART_1)?;
    let block = view.blocks.last().ok_or("no block")?;
    let request = serde_json::from_value(json!({ "kind": "request", "model": null,
        "direction": "Sigue.", "cursor": { "blockId": block.id(), "offset": 0 } }))?;
    run.engine.draft_action(WORK, PART_1, request)?;
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while locks::lock(&run.engine.server).runs.active() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let written = journal(&run)?;
    assert!(written.contains("· draft\n"), "{written}");
    assert!(
        written.contains("- Model: claude-test-model\n"),
        "{written}"
    );
    Ok(())
}

/// A question about the whole work, for `model` or for whoever her settings name.
fn question(model: Option<Model>) -> ChatRequest {
    ChatRequest::Send {
        conversation_id: None,
        branch_id: None,
        text: "¿Quién cuida el faro?".to_owned(),
        selection: None,
        model,
        model_name: None,
        panel: None,
        screen: None,
        prepare: None,
    }
}

/// Asks a question, or for a draft at the end of the part.
fn asks(run: &Run, task: Task, model: Option<Model>) -> Test {
    if task == Task::Chat {
        run.engine.start_chat(WORK.to_owned(), question(model))?;
        return Ok(());
    }
    let view = run.engine.open_branch(WORK, PART_2)?;
    let block = view.blocks.last().ok_or("no block")?;
    let request = serde_json::from_value(json!({ "kind": "request", "model": model,
        "direction": "Que nadie cuide el faro.", "cursor": { "blockId": block.id(), "offset": 0 } }))?;
    run.engine.draft_action(WORK, PART_2, request)?;
    Ok(())
}

/// The stage the reply or the draft under way ends at.
fn ended(run: &Run) -> Result<Value, Box<dyn std::error::Error>> {
    loop {
        let stage = match run.events.recv_timeout(Duration::from_secs(60))? {
            EngineEvent::Team(TeamEvent::DraftUpdated(update)) => json!(update)["stage"].take(),
            EngineEvent::Team(TeamEvent::ChatUpdated(update)) => {
                json!(update.conversation.turns[0].stage)
            }
            _ => continue,
        };
        if stage != "thinking" {
            return Ok(stage);
        }
    }
}

/// Her settings give the chat to Codex, and it is not connected: Claude answers, as the composer says
/// (24 December 2026), and what it proposes is its own.
#[test]
fn claude_answers_while_codex_is_away() -> Test {
    let (run, fake) = space(Task::Chat, true)?;
    let memory = json!({ "layer": "space", "target": "memory/faro", "operation": "add",
        "text": "Nadie cuida el faro.", "title": "El faro", "kind": "preference" });
    reads_and_proposes(&fake, "read_decisions", ("propose_memory", &memory))?;
    asks(&run, Task::Chat, None)?;
    assert_eq!(ended(&run)?, "done");
    fake.called()?;
    let tray = fs::read_to_string(run.space.path().join(".vivarium/agent/tray.json"))?;
    assert!(tray.contains(r#""ai:claude""#), "{tray}");
    let written = journal(&run)?;
    assert!(written.contains("- AI: Claude Code\n"), "{written}");
    Ok(())
}

/// The same for the drafts, as their card says.
#[test]
fn claude_drafts_while_codex_is_away() -> Test {
    let (run, fake) = space(Task::Draft, true)?;
    let draft = json!({ "prose": "Nadie cuidaba el faro.", "advances": "Nada.",
        "invented": "Nada.", "decided": "Nada." });
    reads_and_proposes(&fake, "read_decisions", ("propose_draft", &draft))?;
    asks(&run, Task::Draft, None)?;
    assert_eq!(ended(&run)?, "done");
    fake.called()?;
    let state = json!(run.engine.draft_state(WORK, PART_2)?);
    assert_eq!(state["versions"][0]["model"], "claude", "{state}");
    let written = journal(&run)?;
    assert!(written.contains("- AI: Claude Code\n"), "{written}");
    Ok(())
}

/// What she asks of Codex by name, a conversation she moved to it or one draft, is Codex's or nobody's.
#[test]
fn what_she_asks_of_codex_by_name_is_not_done_by_claude() -> Test {
    for task in [Task::Chat, Task::Draft] {
        let (run, fake) = space(task, true)?;
        asks(&run, task, Some(Model::Codex))?;
        assert_eq!(ended(&run)?, "disconnected");
        assert!(fake.read("claude-prompt").is_err(), "{task:?}");
    }
    Ok(())
}

/// Asks `model` for one reading of a part.
fn asks_to_read(run: &Run, reading: &str, model: Model) -> Test {
    let request = ReadingRequest {
        readings: vec![reading.to_owned()],
        revision: run.engine.open_branch(WORK, PART_2)?.revision,
        selection: None,
        model: Some(model),
    };
    run.engine
        .start_readings(WORK.to_owned(), PART_2.to_owned(), request, true)?;
    Ok(())
}

/// What the reading under way says when it ends.
fn read(run: &Run) -> Result<ReviewProgress, Box<dyn std::error::Error>> {
    loop {
        if let EngineEvent::Team(TeamEvent::ReviewProgress(progress)) =
            run.events.recv_timeout(Duration::from_secs(60))?
            && !matches!(
                progress.stage,
                ReviewStage::ReadingBranch | ReviewStage::ReadingContext | ReviewStage::Reviewing
            )
        {
            return Ok(progress);
        }
    }
}

/// Claude makes the reading Codex cannot, and she is told why. One that Codex began is tried again only when it
/// is the one against the facts.
#[test]
fn claude_makes_the_reading_codex_cannot_and_says_why() -> Test {
    use crate::team::payload::ConsistencyProvider::Claude;
    use crate::team::payload::ConsistencyProvider::Codex;
    let (off, expired, failed) = (
        Some(SameModelReason::CodexOff),
        Some(SameModelReason::CodexExpired),
        Some(SameModelReason::CodexFailed),
    );
    let (away, there) = ("Not logged in\n", "Logged in using ChatGPT\n");
    for (reading, status, fails, by, why) in [
        ("writing", away, "", Claude, off),
        ("story", away, "", Claude, off),
        ("story", there, "Unavailable", Claude, failed),
        ("story", there, "401 Unauthorized", Claude, expired),
        ("writing", there, "Unavailable", Codex, None),
    ] {
        let (run, fake) = space(Task::Presence, true)?;
        fake.set("status", status)?;
        let event = json!({ "type": "turn.failed", "error": { "message": fails } });
        fake.set("events", &format!("{event}\n"))?;
        asks_to_read(&run, reading, Model::Codex)?;
        let ended = read(&run)?;
        let told = (ended.provider, ended.same_model_reason);
        assert_eq!(told, (Some(by), why), "{reading}, {status}{fails}");
        assert_eq!(fake.read("claude-prompt").is_ok(), by == Claude);
    }
    Ok(())
}

/// A reading of the facts that neither program can make says what Claude lacks, as any other reading does: it is
/// on this Mac, with no session.
#[test]
fn a_reading_of_the_facts_that_nobody_can_make_says_what_claude_lacks() -> Test {
    for model in [Model::Codex, Model::Claude] {
        let (run, fake) = space(Task::Presence, false)?;
        fake.set("status", "Not logged in\n")?;
        asks_to_read(&run, "story", model)?;
        let ended = read(&run)?;
        assert_eq!(ended.stage, ReviewStage::SignedOut, "{model:?}");
        assert_eq!(ended.provider, Some(ConsistencyProvider::Claude));
    }
    Ok(())
}

/// The second reading is made by the one it was asked of, or by nobody: another would not be the pair of eyes
/// she was told of.
#[test]
fn a_second_reading_asked_of_a_codex_that_is_away_is_made_by_nobody() -> Test {
    let (run, fake) = space(Task::Presence, true)?;
    run.engine.open_branch(WORK, PART_2)?;
    let request = SecondReadingRequest {
        trigger: SecondReadingTrigger::Approve,
        model: Some(Model::Codex),
    };
    run.engine.start_second_reading(
        WORK,
        PART_2,
        request,
        Connected {
            claude: true,
            codex: true,
        },
    )?;
    let ended = read(&run)?;
    assert_eq!(ended.stage, ReviewStage::SignedOut);
    assert_eq!(ended.provider, Some(ConsistencyProvider::Codex));
    assert!(fake.read("claude-prompt").is_err());
    Ok(())
}

/// Git records the close with nothing held: a save is taken meanwhile and still waits for a version of its own, and the close's
/// proposals take no other decision.
#[test]
fn a_save_is_taken_while_git_records_the_close_and_its_proposals_are_held_still() -> Test {
    let (run, _fake) = closed(false)?;
    let space = run.space.path().to_path_buf();
    ask_in(&space, &["init", "-q", "-b", "main"])?;
    let id = run.engine.cycle_close(WORK, PART_1)?.proposals[0]
        .id
        .clone();
    let no = || CloseDecision::Reject { reason: None };
    run.engine.decide_cycle_close(WORK, PART_1, &id, no())?;
    let base = run.engine.open_branch(WORK, PART_2)?.revision;
    let (finishing, meanwhile) = (run.engine.clone(), run.engine.clone());

    let (finished, (saved, decided)) = while_git_waits(
        (&space, "commit-tree"),
        move || finishing.finish_cycle_close(WORK, PART_1),
        move || {
            let edits = vec![paragraph_edit("Escrito mientras tanto.")];
            let saved = meanwhile.save_branch(WORK, PART_2, edits, &base, false, None);
            (
                saved.map(drop),
                meanwhile.decide_cycle_close(WORK, PART_1, &id, no()),
            )
        },
    )?;

    finished?;
    saved?;
    assert!(matches!(decided, Err(EngineError::Invalid(_))));
    assert!(run.engine.version(Moment::Now).is_recorded());
    let last = ask_in(&space, &["show", &format!("HEAD:{WORK}/{PART_2}")])?;
    assert!(last.contains("Escrito mientras tanto."), "{last}");
    Ok(())
}

/// Asks for a draft of the part and gives the lines of each stanza of what came, with the version's id.
fn drafted_lines(run: &Run) -> Result<(String, Vec<String>), Box<dyn std::error::Error>> {
    asks(run, Task::Draft, None)?;
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while locks::lock(&run.engine.server).runs.active() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let mut state = run.engine.draft_state(WORK, PART_2)?;
    let version = state.versions.pop().ok_or("no draft")?;
    let lines = version
        .paragraphs
        .iter()
        .map(|runs| runs.iter().map(|run| run.text.as_str()).collect())
        .collect();
    Ok((version.id, lines))
}

#[test]
fn a_draft_for_a_poem_keeps_its_lines_from_the_proposal_to_the_file() -> Test {
    let (run, fake) = space(Task::Draft, false)?;
    becomes_verse(&run.engine, WORK, "part")?;
    // Vivarium's tools answer once the run says it has started.
    fake.set("started", "{\"type\":\"thread.started\"}\n")?;
    let prose = "La marea sube\n  y el faro calla.\n\nNora espera.";
    fake.calls(
        "propose_draft",
        &json!({ "prose": prose, "advances": "a", "invented": "b", "decided": "c" }),
    )?;
    let (id, lines) = drafted_lines(&run)?;
    assert!(fake.read("prompt")?.contains("This part is verse"));
    assert_eq!(lines, ["La marea sube\n  y el faro calla.", "Nora espera."]);
    run.engine
        .draft_action(WORK, PART_2, DraftAction::Accept { id })?;
    let written = fs::read_to_string(run.space.path().join(WORK).join(PART_2))?;
    assert!(
        written.contains("\n\nLa marea sube\n  y el faro calla.\n\nNora espera.\n\n"),
        "{written:?}"
    );
    Ok(())
}
