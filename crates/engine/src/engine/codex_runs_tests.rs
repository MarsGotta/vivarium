//! Every run with Codex, on a real author space: a `codex` on the run's PATH that speaks the CLI's
//! status and run protocols, asks Vivarium's server what an agent asks it first, calls no model and
//! records what it was given.

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::Engine;
use super::decisions_tests::{DECISION, told};
use super::relation_scenes_tests::tidewater;
use super::tool_server_tests::{PART_1, PART_2, Run, Test, WORK, started};
use crate::ai::chat::ChatRequest;
use crate::ai::test_runs;
use crate::payload::{DiscussionRequest, ReviewStage};
use crate::settings::{Model, Task};
use crate::{PresenceScope, ViewDocument};

const SCRIPT: &str = r#"#!/bin/sh
here=${0%/*}
if [ "$1" = features ]; then echo 'shell_tool stable true'; exit 0; fi
for a; do
  if [ "$a" = status ]; then /bin/cat "$here/status" >&2; exit 0; fi
done
/bin/cat > "$here/prompt"
for a; do
  case "$a" in mcp_servers=*) url=$(printf %s "$a" | /usr/bin/sed 's/.*url="\([^"]*\)".*/\1/');; esac
done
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
if [ -f "$here/call" ]; then post "$(/bin/cat "$here/call")" > "$here/called"; fi
if [ -f "$here/touch" ]; then echo 'changed by the run' >> "$(/bin/cat "$here/touch")"; /bin/sleep 5; fi
/bin/cat "$here/events"
: > "$here/done"
"#;

const COMPLETED: &str = r#"{"type":"turn.completed"}"#;

/// The `codex` a test puts on the run's PATH.
struct Fake(tempfile::TempDir);

impl Fake {
    fn new(engine: &Engine) -> Result<Self, Box<dyn Error>> {
        let folder = tempfile::tempdir()?;
        let program = folder.path().join("codex");
        fs::write(&program, SCRIPT)?;
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755))?;
        let fake = Self(folder);
        fake.set("status", "Logged in using ChatGPT\n")?;
        fake.set("events", &format!("{COMPLETED}\n"))?;
        engine.claude.codex_found_in(fake.0.path());
        Ok(fake)
    }

    fn set(&self, name: &str, text: &str) -> std::io::Result<()> {
        fs::write(self.0.path().join(name), text)
    }

    /// Has the run call one tool of Vivarium's.
    fn calls(&self, tool: &str, arguments: &Value) -> std::io::Result<()> {
        let call = json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call",
            "params": { "name": tool, "arguments": arguments } });
        self.set("call", &call.to_string())
    }

    fn read(&self, name: &str) -> std::io::Result<String> {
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
    fn called(&self) -> Test {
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

fn on_codex(engine: &Engine, tasks: &[Task]) -> Test {
    for task in tasks {
        engine.choose_agent_model(*task, Some("codex".to_owned()), None, true)?;
    }
    Ok(())
}

/// The Tidewater work open, with its published part's editor open, and the close on Codex.
fn closing() -> Result<(Run, Fake), Box<dyn Error>> {
    let run = started()?;
    run.open_work()?;
    run.engine.open_branch(WORK, PART_1)?;
    on_codex(&run.engine, &[Task::Close])?;
    let fake = Fake::new(&run.engine)?;
    Ok((run, fake))
}

#[test]
fn the_close_runs_with_codex_and_its_proposals_wait_for_her() -> Test {
    let (run, fake) = closing()?;
    fake.calls(
        "propose_change",
        &json!({ "path": "where-we-are.md", "quote": "La marea sube y el faro sigue apagado.", "replacement": "La marea baja." }),
    )?;
    assert_eq!(run.engine.run_cycle_close(WORK, PART_1)?, ReviewStage::Done);
    fake.called()?;
    holds("close", &fake)?;
    assert_eq!(run.engine.cycle_close(WORK, PART_1)?.proposals.len(), 1);
    Ok(())
}

#[test]
fn a_close_with_codex_tells_the_limit_and_the_expired_session_apart() -> Test {
    for (message, stage) in [
        ("You've hit your usage limit.", ReviewStage::UsageLimit),
        ("401 Unauthorized", ReviewStage::SignedOut),
        ("Unavailable", ReviewStage::Error),
    ] {
        let (run, fake) = closing()?;
        let failed = json!({ "type": "turn.failed", "error": { "message": message } });
        fake.set("events", &format!("{failed}\n"))?;
        assert_eq!(
            run.engine.run_cycle_close(WORK, PART_1)?,
            stage,
            "{message}"
        );
        assert!(!run.engine.cycle_close(WORK, PART_1)?.prepared);
    }
    let (run, fake) = closing()?;
    fake.set("status", "Not logged in\n")?;
    assert_eq!(
        run.engine.run_cycle_close(WORK, PART_1)?,
        ReviewStage::SignedOut
    );
    assert!(
        fake.read("prompt").is_err(),
        "nothing is asked without a session"
    );
    Ok(())
}

#[test]
fn a_run_with_codex_that_changes_a_file_is_an_integrity_error() -> Test {
    let (run, fake) = closing()?;
    let part = run.space.path().join(WORK).join(PART_2);
    fake.set("touch", &part.to_string_lossy())?;
    assert_eq!(
        run.engine.run_cycle_close(WORK, PART_1)?,
        ReviewStage::IntegrityError
    );
    Ok(())
}

#[test]
fn a_propagation_runs_with_codex() -> Test {
    let run = told()?;
    on_codex(&run.engine, &[Task::Close])?;
    let fake = Fake::new(&run.engine)?;
    fake.calls(
        "propose_change",
        &json!({ "path": "outline.md", "quote": "Las dos esperaban juntas.", "replacement": "Nora espera sola." }),
    )?;
    assert_eq!(
        run.engine.run_propagation(WORK, DECISION)?,
        ReviewStage::Done
    );
    fake.called()?;
    holds("propagation", &fake)
}

#[test]
fn the_attribution_of_canon_lines_runs_with_codex() -> Test {
    let run = started()?;
    run.open_work()?;
    let document = run
        .engine
        .import_canon(WORK, "Mareas.html", "<p>La marea subía.</p>".as_bytes())?
        .document
        .id;
    on_codex(&run.engine, &[Task::Migration])?;
    let fake = Fake::new(&run.engine)?;
    fake.calls(
        "propose_attribution",
        &json!({ "attributions": [{ "line": "l0001", "speaker": "Nora", "reason": "La marea." }] }),
    )?;
    assert_eq!(
        run.engine.attribute_canon(WORK, &document)?,
        ReviewStage::Done
    );
    fake.called()?;
    holds("canon", &fake)
}

fn copy(from: &Path, to: &Path) -> Test {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[test]
fn a_bring_in_runs_with_codex() -> Test {
    let space = tempfile::tempdir()?;
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/legacy-tidewater-space");
    copy(&fixture, space.path())?;
    let (events, _inbox) = std::sync::mpsc::channel();
    let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
    engine.open_space(space.path());
    on_codex(&engine, &[Task::Migration])?;
    let fake = Fake::new(&engine)?;
    fake.calls("list_legacy_files", &json!({}))?;
    assert_eq!(
        engine.run_migration_proposal("tidewater")?,
        ReviewStage::Done
    );
    fake.called()?;
    holds("migration", &fake)
}

#[test]
fn preparing_a_view_and_proposing_an_example_run_with_codex() -> Test {
    let run = started()?;
    fs::write(
        run.space.path().join(WORK).join("tone.md"),
        "---\ntype: Tone\n---\n\n**Nora.** Cuenta la marea en presente.\n",
    )?;
    run.open_work()?;
    on_codex(&run.engine, &[Task::Migration])?;
    let tone = ViewDocument::Work {
        work_id: WORK.to_owned(),
        id: "tone.md".to_owned(),
    };
    let fake = Fake::new(&run.engine)?;
    fake.calls("read_paragraphs", &json!({}))?;
    assert_eq!(run.engine.run_view_marks(&tone)?.stage, ReviewStage::Done);
    fake.called()?;
    holds("view marks", &fake)?;
    assert_eq!(
        run.engine.run_head_example(&tone, 0)?.stage,
        ReviewStage::Done
    );
    holds("example", &fake)
}

#[test]
fn a_presence_check_and_what_it_is_told_with_codex() -> Test {
    let (_space, engine) = tidewater(
        "Nora Vance abrió la puerta.\n",
        "Iris Calloway miró el mar.\n",
    )?;
    on_codex(&engine, &[Task::Presence])?;
    let fake = Fake::new(&engine)?;
    let part = PresenceScope::Part {
        branch: PART_2.to_owned(),
    };
    assert_eq!(
        engine.check_presence(super::relation_scenes_tests::WORK, &part)?,
        ReviewStage::Done
    );
    holds("presence", &fake)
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
                branch_id: PART_2.to_owned(),
                text: "¿Qué pasa aquí?".to_owned(),
                selection: None,
                model: None,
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

#[test]
fn a_draft_names_only_its_own_tools() -> Test {
    answering(
        |run| {
            let view = run.engine.open_branch(WORK, PART_2)?;
            let block = view.blocks.last().ok_or("no block")?;
            let cursor = serde_json::from_value(json!({ "blockId": block.id(), "offset": 0 }))?;
            let request = crate::DraftAction::Request {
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
            let lenses = opened
                .review_lenses
                .iter()
                .map(|lens| lens.id.clone())
                .take(2);
            run.engine.open_branch(WORK, PART_2)?;
            run.engine.start_review(
                WORK.to_owned(),
                PART_2.to_owned(),
                lenses.collect(),
                None,
                Some(Model::Codex),
            )?;
            Ok(())
        },
        "review",
    )
}

#[test]
fn a_reply_to_a_comment_names_only_its_own_tools() -> Test {
    answering(
        |run| {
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
        },
        "discussion",
    )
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
    let made = test_runs::Made {
        base: &base,
        branch: PART_2,
        revision: String::new(),
        comment: &comment,
        files: Vec::new(),
        document: String::new(),
    };
    for (name, server) in test_runs::all(made).ok_or("a run has no server")? {
        let prompts = if name == "lessons" {
            format!(
                "{}\n{}",
                crate::ai::lessons::prompt(&[]),
                crate::ai::lessons::corrections_prompt(&[])
            )
        } else {
            String::new()
        };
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
