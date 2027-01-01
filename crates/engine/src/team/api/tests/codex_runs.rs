//! Every run with Codex, on a real author space: a `codex` on the run's PATH that speaks the CLI's
//! status and run protocols, asks Vivarium's server what an assistant asks it first, calls no model and
//! records what it was given.

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::base::assistants::Model;
use crate::bring_in::api::tests::migration_part_labels::{FOLDER, prepared};
use crate::engine::Engine;
use crate::library::space;
use crate::phone::host::ai::{AiCall, AiContext, AiReply};
use crate::roots::api::tests::relation_scenes::tidewater;
use crate::story::presence::PresenceScope;
use crate::team::api::tests::tool_server::{PART_2, Run, Test, WORK, started};
use crate::team::assistants::Task;
use crate::team::chat::ChatRequest;
use crate::team::drafts::DraftAction;
use crate::team::payload::{DiscussionRequest, ReviewStage};
use crate::team::review::ReadingRequest;
use crate::team::tools;

const SCRIPT: &str = r#"#!/bin/sh
here=${0%/*}
if [ "$1" = features ]; then echo 'shell_tool stable true'; exit 0; fi
for a; do
  if [ "$a" = status ]; then /bin/cat "$here/status" >&2; if [ -f "$here/broken" ]; then exit 2; fi; exit 0; fi
done
/bin/cat > "$here/prompt"
url=
for a; do
  case "$a" in mcp_servers=*) url=$(printf %s "$a" | /usr/bin/sed 's/.*url="\([^"]*\)".*/\1/');; esac
done
# A turn with no tools: it is told the shape of its answer instead.
if [ -z "$url" ]; then
  printf '%s\n' "$@" > "$here/arguments"
  last=
  for a; do if [ "$last" = --output-schema ]; then /bin/cat "$a" > "$here/schema"; fi; last=$a; done
  if [ -f "$here/wait" ]; then /bin/sleep 40; fi
  /bin/cat "$here/events"; : > "$here/done"; exit 0
fi
session=
post() {
  /usr/bin/curl -sS -m 20 -D "$here/headers" -H "Authorization: Bearer $VIVARIUM_MCP_TOKEN" \
    -H 'Accept: application/json, text/event-stream' -H 'Content-Type: application/json' \
    -H "mcp-session-id: $session" -H 'mcp-protocol-version: 2025-06-18' -d "$1" "$url"
}
post '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"codex","version":"1"}}}' > "$here/initialize"
session=$(/usr/bin/sed -n 's/^mcp-session-id: *//p' "$here/headers" | /usr/bin/tr -d '\r')
post '{"jsonrpc":"2.0","method":"notifications/initialized"}' > /dev/null
post '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' > "$here/tools"
if [ -f "$here/started" ]; then /bin/cat "$here/started"; fi
if [ -f "$here/call" ]; then while IFS= read -r line || [ -n "$line" ]; do
  # A line that says so has the run wait where it is until it is let go.
  if [ "$line" = hold ]; then : > "$here/held"; while [ ! -f "$here/go" ]; do /bin/sleep 0.05; done; continue; fi
  post "$line" > "$here/called"
done < "$here/call"; fi
if [ -f "$here/touch" ]; then echo 'changed by the run' >> "$(/bin/cat "$here/touch")"; /bin/sleep 5; fi
/bin/cat "$here/events"
: > "$here/done"
"#;

/// A `claude` without a session. It is always there: a run that found none in the folder it was given would
/// look for the one of whoever runs the tests.
const SIGNED_OUT_CLAUDE: &str = r#"#!/bin/sh
if [ "$1" = --version ]; then echo '9.9.9 (Claude Code)'; exit 0; fi
if [ "$1" = auth ]; then echo '{"loggedIn":false}'; exit 1; fi
: > "${0%/*}/claude-was-asked"
exit 1
"#;

pub(crate) const COMPLETED: &str = r#"{"type":"turn.completed"}"#;

/// The `codex` a test puts on the run's PATH.
pub(crate) struct Fake(tempfile::TempDir);

impl Fake {
    pub(crate) fn new(engine: &Engine) -> Result<Self, Box<dyn Error>> {
        let folder = tempfile::tempdir()?;
        for (name, script) in [("codex", SCRIPT), ("claude", SIGNED_OUT_CLAUDE)] {
            let program = folder.path().join(name);
            fs::write(&program, script)?;
            fs::set_permissions(&program, fs::Permissions::from_mode(0o755))?;
        }
        let fake = Self(folder);
        fake.set("status", "Logged in using ChatGPT\n")?;
        fake.set("events", &format!("{COMPLETED}\n"))?;
        engine.programs.codex_found_in(fake.0.path());
        engine.programs.claude_found_in(fake.0.path());
        Ok(fake)
    }

    pub(crate) fn set(&self, name: &str, text: &str) -> std::io::Result<()> {
        fs::write(self.0.path().join(name), text)
    }

    /// Has the run call one tool of Vivarium's.
    pub(crate) fn calls(&self, tool: &str, arguments: &Value) -> std::io::Result<()> {
        let call = json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call",
            "params": { "name": tool, "arguments": arguments } });
        self.set("call", &call.to_string())
    }

    pub(crate) fn read(&self, name: &str) -> std::io::Result<String> {
        fs::read_to_string(self.0.path().join(name))
    }

    /// Waits for a run that answers later to have said all it says.
    fn done(&self) -> Test {
        let until = Instant::now() + Duration::from_secs(60);
        while !self.0.path().join("done").exists() {
            if Instant::now() > until {
                return Err("the fake codex was never run to its end".into());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Ok(())
    }

    /// The JSON of an answer of the server, which comes as an event of a stream.
    fn answer(&self, name: &str) -> Result<Value, Box<dyn Error>> {
        let text = self.read(name)?;
        let data = text
            .lines()
            .find_map(|line| {
                line.strip_prefix("data:")
                    .filter(|data| data.trim_start().starts_with('{'))
            })
            .unwrap_or(&text);
        Ok(serde_json::from_str(data.trim())?)
    }

    /// The tool the run called was taken.
    pub(crate) fn called(&self) -> Test {
        let answer = self.answer("called")?;
        assert_ne!(answer["result"]["isError"], true, "{answer}");
        assert!(answer["result"]["content"].is_array(), "{answer}");
        Ok(())
    }
}

/// The words of `text` that are written as a tool's name is.
fn tools_named(text: &str) -> BTreeSet<&str> {
    const VERBS: [&str; 7] = [
        "read_", "list_", "propose_", "search_", "query_", "begin_", "reply_",
    ];
    text.split(|c: char| !(c.is_ascii_lowercase() || c == '_'))
        .filter(|word| VERBS.iter().any(|verb| word.starts_with(verb)))
        .collect()
}

/// Every tool a run's prompt, instructions or descriptions name is one it offers, and what it is told
/// at the start is short enough to be shown.
fn tells_only_of_its_own(run: &str, prompt: &str, instructions: &str, tools: &[(String, String)]) {
    let offered: BTreeSet<&str> = tools.iter().map(|(name, _)| name.as_str()).collect();
    assert!(
        instructions.chars().count() <= 512,
        "{run}: {} characters of instructions",
        instructions.chars().count()
    );
    let first = instructions.lines().next().unwrap_or_default();
    assert!(
        first.chars().count() <= 250,
        "{run}: the first line is cut: {first}"
    );
    let said = tools.iter().map(|(_, description)| description.as_str());
    for text in [prompt, instructions].into_iter().chain(said) {
        for named in tools_named(text) {
            assert!(
                offered.contains(named),
                "{run} names {named}, which it does not offer"
            );
        }
    }
    for (tool, description) in tools {
        assert!(
            tool == "query_graph" || tool == "search_work" || description.chars().count() <= 600,
            "{run}: the description of {tool} is too long"
        );
    }
}

/// Holds what the fake was told to what the server of its run offers.
fn holds(run: &str, fake: &Fake) -> Test {
    let initialized = fake.answer("initialize")?;
    let instructions = initialized["result"]["instructions"]
        .as_str()
        .ok_or("no instructions")?;
    assert!(instructions.contains("read_more"), "{run}: {instructions}");
    let listed = fake.answer("tools")?;
    let tools: Vec<(String, String)> = listed["result"]["tools"]
        .as_array()
        .ok_or("no tools")?
        .iter()
        .map(|tool| {
            let text = |key: &str| tool[key].as_str().unwrap_or_default().to_owned();
            (text("name"), text("description"))
        })
        .collect();
    tells_only_of_its_own(run, &fake.read("prompt")?, instructions, &tools);
    Ok(())
}

pub(crate) fn on_codex(engine: &Engine, tasks: &[Task]) -> Test {
    for task in tasks {
        engine.choose_agent_model(*task, Some("codex".to_owned()), None, true)?;
    }
    Ok(())
}

/// A work whose presence check goes to Codex: a run that ends before the call that asked for it does.
fn checking() -> Result<(tempfile::TempDir, Engine, Fake), Box<dyn Error>> {
    let (space, engine) = tidewater(
        "Nora Vance abrió la puerta.\n",
        "Iris Calloway miró el mar.\n",
    )?;
    on_codex(&engine, &[Task::Presence])?;
    let fake = Fake::new(&engine)?;
    Ok((space, engine, fake))
}

fn check(engine: &Engine) -> Result<ReviewStage, Box<dyn Error>> {
    let part = PresenceScope::Part {
        branch: PART_2.to_owned(),
    };
    Ok(engine.check_presence(crate::roots::api::tests::relation_scenes::WORK, &part)?)
}

#[test]
fn a_presence_check_runs_with_codex_and_what_it_calls_is_taken() -> Test {
    let (_space, engine, fake) = checking()?;
    fake.calls("list_scenes", &json!({}))?;
    assert_eq!(check(&engine)?, ReviewStage::Done);
    fake.called()?;
    holds("presence", &fake)
}

#[test]
fn a_run_with_codex_tells_the_limit_and_the_expired_session_apart() -> Test {
    for (message, stage) in [
        ("You've hit your usage limit.", ReviewStage::UsageLimit),
        ("401 Unauthorized", ReviewStage::SignedOut),
        ("Unavailable", ReviewStage::Error),
    ] {
        let (_space, engine, fake) = checking()?;
        let failed = json!({ "type": "turn.failed", "error": { "message": message } });
        fake.set("events", &format!("{failed}\n"))?;
        assert_eq!(check(&engine)?, stage, "{message}");
    }
    Ok(())
}

/// While Codex is not connected its tasks are Claude's, as Settings shows them (24 December 2026): it is
/// Claude's answer that counts, and here Claude has no session either.
#[test]
fn a_run_of_a_codex_that_is_away_goes_to_claude() -> Test {
    for (status, broken) in [("Not logged in\n", false), ("Segmentation fault\n", true)] {
        let (_space, engine, fake) = checking()?;
        fake.set("status", status)?;
        if broken {
            fake.set("broken", "")?;
        }
        assert_eq!(check(&engine)?, ReviewStage::SignedOut, "{status}");
        for asked in ["prompt", "claude-was-asked"] {
            assert!(
                fake.read(asked).is_err(),
                "nothing is asked without a session"
            );
        }
    }
    Ok(())
}

/// The published part of the test space, whose cycle can be closed.
pub(crate) const PART_1: &str = "branches/ep3-harvest-festival/ch-05-iris/part-1.md";

#[test]
fn a_close_runs_with_codex_and_what_it_calls_is_taken() -> Test {
    let run = started()?;
    run.open_work()?;
    on_codex(&run.engine, &[Task::Close])?;
    let fake = Fake::new(&run.engine)?;
    fake.calls("read_where_we_are", &json!({}))?;
    run.engine.open_branch(WORK, PART_1)?;
    assert_eq!(run.engine.run_cycle_close(WORK, PART_1)?, ReviewStage::Done);
    fake.called()?;
    holds("close", &fake)
}

#[test]
fn a_folder_is_brought_in_with_codex_and_what_it_calls_is_taken() -> Test {
    let (_folder, space) = prepared(&[])?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-24T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    on_codex(&engine, &[Task::Migration])?;
    let fake = Fake::new(&engine)?;
    fake.calls("list_legacy_files", &json!({}))?;
    assert_eq!(engine.run_migration_proposal(FOLDER)?, ReviewStage::Done);
    fake.called()?;
    holds("bring in", &fake)
}

#[test]
fn a_run_with_codex_that_changes_a_file_is_an_integrity_error() -> Test {
    let (space, engine, fake) = checking()?;
    let part = space
        .path()
        .join(crate::roots::api::tests::relation_scenes::WORK)
        .join(PART_2);
    fake.set("touch", &part.to_string_lossy())?;
    assert_eq!(check(&engine)?, ReviewStage::IntegrityError);
    Ok(())
}

/// A chat, a draft, a review and a reply answer later: each is held to what it was told.
fn answering(start: impl FnOnce(&Run) -> Test, run_name: &str) -> Test {
    let run = started()?;
    run.open_work()?;
    on_codex(&run.engine, &[Task::Chat, Task::Draft, Task::Review])?;
    let fake = Fake::new(&run.engine)?;
    start(&run)?;
    fake.done()?;
    holds(run_name, &fake)
}

#[test]
fn a_chat_turn_names_only_its_own_tools() -> Test {
    answering(
        |run| {
            let request = ChatRequest::Send {
                conversation_id: None,
                branch_id: Some(PART_2.to_owned()),
                text: "¿Qué pasa aquí?".to_owned(),
                selection: None,
                model: None,
                model_name: None,
                panel: None,
                screen: None,
                prepare: None,
            };
            run.engine.open_branch(WORK, PART_2)?;
            run.engine.start_chat(WORK.to_owned(), request)?;
            Ok(())
        },
        "chat",
    )
}

/// E35 from the phone: a reading it asked for tells it how it ended, so that it can say why and go on with another model.
#[test]
fn a_reading_asked_from_the_phone_tells_it_how_it_ended() -> Test {
    let run = started()?;
    let index = run.space.path().join(WORK).join("index.md");
    fs::write(
        index,
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: serial\n---\n",
    )?;
    run.open_work()?;
    let fake = Fake::new(&run.engine)?;
    let failed =
        json!({ "type": "turn.failed", "error": { "message": "You've hit your usage limit." } });
    fake.set("events", &format!("{failed}\n"))?;
    let hub = tempfile::tempdir()?;
    let id = space::keep_id(run.space.path(), None)?;
    let context = AiContext {
        folder: hub.path(),
        device: "iPhone de prueba",
        space: Some(&id),
    };
    let read = AiCall::Read {
        id: "phone-1".to_owned(),
        work_id: WORK.to_owned(),
        branch_id: PART_2.to_owned(),
        request: Box::new(ReadingRequest {
            readings: vec!["story".to_owned()],
            revision: run.engine.open_branch(WORK, PART_2)?.revision,
            selection: None,
            model: Some(Model::Codex),
        }),
    };
    let reply = run.engine.serve_phone_ai(&context, read);
    assert!(matches!(reply, AiReply::Started { .. }), "{reply:?}");
    the_phone_hears_the_usage_limit(&run.engine, &context)
}

/// Asks for the readings of the part, as the phone does, until they say that the limit of use was reached.
fn the_phone_hears_the_usage_limit(engine: &Engine, context: &AiContext<'_>) -> Test {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        let asked = AiCall::Reading {
            work_id: WORK.to_owned(),
            branch_id: PART_2.to_owned(),
        };
        let AiReply::Reading {
            running, progress, ..
        } = engine.serve_phone_ai(context, asked)
        else {
            return Err("not the readings".into());
        };
        if progress[0]["stage"] == "usageLimit" {
            assert_eq!(progress[0]["provider"], "codex");
            assert!(!running, "it is over");
            return Ok(());
        }
        assert!(Instant::now() < until, "the phone never heard: {progress}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// «¿Qué hilos quedan?», with no part: the author took it off the question.
fn about_the_whole_work() -> ChatRequest {
    ChatRequest::Send {
        conversation_id: None,
        branch_id: None,
        text: "¿Qué hilos quedan?".to_owned(),
        selection: None,
        model: None,
        model_name: None,
        panel: None,
        screen: None,
        prepare: None,
    }
}

/// Whether each turn of the conversation is about no part, once there is one: it is written after the
/// assistant has ended.
fn turns_without_a_part(run: &Run, id: &str) -> Result<Vec<bool>, Box<dyn Error>> {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        let conversations = run.engine.conversations(WORK)?;
        let turns: Vec<_> = conversations
            .into_iter()
            .filter(|conversation| conversation.id == id)
            .flat_map(|conversation| conversation.turns)
            .map(|turn| turn.branch.is_none())
            .collect();
        if !turns.is_empty() || Instant::now() > until {
            return Ok(turns);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_question_about_the_whole_work_carries_no_part() -> Test {
    let run = started()?;
    run.open_work()?;
    run.engine.open_branch(WORK, PART_2)?;
    on_codex(&run.engine, &[Task::Chat])?;
    let fake = Fake::new(&run.engine)?;
    let id = run
        .engine
        .start_chat(WORK.to_owned(), about_the_whole_work())?;
    fake.done()?;
    let prompt = fake.read("prompt")?;
    assert!(
        prompt.contains("none, the author asks about the whole work"),
        "«dónde estás» says so"
    );
    assert!(prompt.contains("answering about the whole work"));
    assert!(
        !prompt.contains(PART_2),
        "the part she has open is not named"
    );
    assert_eq!(turns_without_a_part(&run, &id)?, [true]);
    Ok(())
}

#[test]
fn a_draft_names_only_its_own_tools() -> Test {
    answering(
        |run| {
            let view = run.engine.open_branch(WORK, PART_2)?;
            let block = view.blocks.last().ok_or("no block")?;
            let cursor = serde_json::from_value(json!({ "blockId": block.id(), "offset": 0 }))?;
            let request = DraftAction::Request {
                cursor: Some(cursor),
                direction: "Sigue.".to_owned(),
                model: Some(Model::Codex),
            };
            run.engine.draft_action(WORK, PART_2, request)?;
            Ok(())
        },
        "draft",
    )
}

#[test]
fn a_review_names_only_its_own_tools() -> Test {
    answering(
        |run| {
            // The review's lenses come from the work's kit.
            fs::write(
                run.space.path().join(WORK).join("index.md"),
                "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: serial\n---\n",
            )?;
            let opened = run.engine.open_work(WORK)?;
            run.engine.serve_work(WORK);
            let reading = opened
                .readings
                .iter()
                .find(|reading| reading.id == "writing")
                .ok_or("no reading")?;
            let revision = run.engine.open_branch(WORK, PART_2)?.revision;
            run.engine.start_readings(
                WORK.to_owned(),
                PART_2.to_owned(),
                ReadingRequest {
                    readings: vec![reading.id.clone()],
                    revision,
                    selection: None,
                    model: Some(Model::Codex),
                },
                true,
            )?;
            Ok(())
        },
        "review",
    )
}

/// Asks about a comment of the author on a line of the second part.
fn replying(run: &Run) -> Test {
    let leaves = run.space.path().join(WORK).join(".vivarium/leaves");
    let file = leaves.join(format!("{PART_2}.json"));
    fs::create_dir_all(file.parent().ok_or("no folder")?)?;
    let comment = json!({ "comments": [{ "id": "c1", "author": "author", "label": "voz",
        "quote": "Me quedo.", "prefix": "", "suffix": "", "rationale": "¿Suena a ella?",
        "proposal": null, "status": "open", "reason": null,
        "createdAt": "2026-12-09T12:00:00Z" }], "version": 1 });
    fs::write(file, comment.to_string())?;
    let revision = run.engine.open_branch(WORK, PART_2)?.revision;
    let request = DiscussionRequest {
        revision,
        id: "c1".to_owned(),
        text: Some("Dime más.".to_owned()),
    };
    run.engine
        .discuss_comment(WORK.to_owned(), PART_2.to_owned(), request)?;
    Ok(())
}

#[test]
fn a_reply_to_a_comment_names_only_its_own_tools() -> Test {
    answering(replying, "discussion")
}

#[test]
fn a_reply_to_a_comment_starts_with_what_a_review_starts_with() -> Test {
    let run = started()?;
    run.open_work()?;
    on_codex(&run.engine, &[Task::Review])?;
    let fake = Fake::new(&run.engine)?;
    replying(&run)?;
    fake.done()?;
    let prompt = fake.read("prompt")?;
    let part = fs::read_to_string(run.space.path().join(WORK).join(PART_2))?;
    let last = vivarium_core::split(&part)
        .body
        .trim()
        .lines()
        .last()
        .ok_or("empty")?;
    assert!(
        prompt.contains(last),
        "the part is in the message: {prompt}"
    );
    assert!(prompt.contains("Never say you cannot tell without having looked"));
    Ok(())
}

/// The runs a test cannot easily start are held to the words of the functions that build them.
#[test]
fn what_is_asked_after_a_rejection_and_the_reads_of_every_run_name_only_their_own_tools() -> Test {
    let run = started()?;
    run.open_work()?;
    let base = run.tools().ok_or("no tools")?;
    let comment = serde_json::from_value(json!({ "id": "c1", "author": "author", "label": "voz",
        "quote": "Me quedo.", "prefix": "", "suffix": "", "rationale": "Corto.", "proposal": null,
        "status": "open", "reason": null, "createdAt": "2026-12-09T12:00:00Z" }))?;
    let made = tools::MadeRun {
        base: &base,
        branch: PART_2,
        comment: &comment,
        files: Vec::new(),
        document: String::new(),
    };
    for (name, server) in tools::every_run(made).ok_or("a run has no server")? {
        let prompts = tools::run_prompts(name, PART_2);
        tells_only_of_its_own(
            name,
            &prompts,
            server.told_at_start(),
            &server.descriptions(),
        );
        assert!(server.told_at_start().contains("read_more"), "{name}");
    }
    Ok(())
}
