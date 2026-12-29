//! The tasks that run outside a conversation: who signs what they leave, what the journal says of them
//! and which tool does the two that take one turn. No model is asked anything: `codex` and `claude` are
//! the scripts of the run's PATH.

use std::fs;

use serde_json::{Value, json};

use super::codex_runs_tests::{Fake, PART_1, on_codex};
use super::tool_server_tests::{Run, Test, WORK, started};
use crate::payload::ReviewStage;
use crate::settings::Task;

/// A `claude` with a session. In a run with tools it makes the same calls the fake `codex` does; in a turn
/// with none it prints the answer it was given, unless the shape names its draft, which the real one refuses.
const CONNECTED_CLAUDE: &str = r#"#!/bin/sh
here=${0%/*}
if [ "$1" = --version ]; then echo '9.9.9 (Claude Code)'; exit 0; fi
if [ "$1" = auth ]; then echo '{"loggedIn":true,"authMethod":"claude.ai"}'; exit 0; fi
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

/// The space's test work, with `task` on Codex and the fakes in place; with `away`, Codex has no session
/// and Claude Code does.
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

fn closed(away: bool) -> Result<(Run, Fake), Box<dyn std::error::Error>> {
    let (run, fake) = space(Task::Close, away)?;
    let change = json!({ "path": "where-we-are.md", "quote": "La marea sube y el faro sigue apagado.",
        "replacement": "La marea baja" });
    let call = |tool: &str, arguments: &Value| {
        json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call",
            "params": { "name": tool, "arguments": arguments } })
    };
    let read = call("read_where_we_are", &json!({}));
    fake.set(
        "call",
        &format!("{read}\n{}\n", call("propose_change", &change)),
    )?;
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
fn draft() -> Result<crate::TreeDraft, serde_json::Error> {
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
        .any(|event| matches!(event, crate::EngineEvent::ClaudeStandsIn))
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

/// Stopping a fill ends it, so that the next one can start.
#[test]
fn a_fill_she_stops_ends() -> Test {
    let (run, fake) = space(Task::Chat, false)?;
    fake.set("events", "")?;
    fake.set("wait", "")?;
    let engine = run.engine.clone();
    let fill = std::thread::spawn(move || block_on(engine.fill_root(WORK, "Character", "Iris")));
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while fake.read("arguments").is_err() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    run.engine.stop_fill();
    let stopped = fill.join().map_err(|_| "the fill panicked")??;
    assert!(stopped.is_err());
    assert!(
        until > std::time::Instant::now(),
        "it did not wait for the tool"
    );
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

fn rule(text: &str) -> crate::ai::lessons::Preference {
    crate::ai::lessons::Preference {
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
    let edit = crate::PreferenceEdit {
        rule: "Sin adverbios en mente.".to_owned(),
        scene: String::new(),
        before: String::new(),
        after: String::new(),
    };
    run.engine.add_preference(&edit)?;
    let work = crate::store::Directory::open(&run.space.path().join(WORK))?;
    let ran = crate::ai::Ran::chosen(crate::settings::Model::Claude);
    let write = run.engine.tray_writer(
        &work,
        "Cierre".to_owned(),
        ran,
        super::queue::Proposing::default(),
    );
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
        .decide_tray(Some(WORK), &declined.id, crate::TrayDecision::Reject)?;
    assert!(write(rule("Nada de gerundios")).is_err(), "she declined it");
    let known = super::known_rules(&work);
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
    let work = crate::store::Directory::open(&run.space.path().join(WORK))?;
    let journal: crate::ai::review::RunJournal = std::sync::Arc::new(|_, _, _| {});
    let note = run.engine.reading_note(
        (&work, PART_1),
        "story".to_owned(),
        vec!["a".to_owned()],
        journal,
    );
    note(
        ReviewStage::Done,
        1,
        &crate::ai::Ran::chosen(crate::settings::Model::Codex),
    );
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
    let (space, engine) = super::relation_scenes_tests::tidewater(
        "Nora Vance abrió la puerta.\n",
        "Iris Calloway miró el mar.\n",
    )?;
    on_codex(&engine, &[Task::Presence])?;
    let _fake = Fake::new(&engine)?;
    let part = crate::PresenceScope::Part {
        branch: super::tool_server_tests::PART_2.to_owned(),
    };
    let work = super::relation_scenes_tests::WORK;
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
    while super::lock(&run.engine.server).agent_active() && std::time::Instant::now() < until {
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
