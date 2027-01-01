//! The live process of a conversation, against a fake Claude Code that is a shell script speaking the
//! stream-json protocol: what it is launched with, what is said to it, and what happens when it dies,
//! is interrupted, goes quiet, grows or brings something that was not asked for.

use std::error::Error;
use std::fs;
use std::net::SocketAddr;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

use tokio::sync::mpsc::unbounded_channel;

use super::*;
use crate::base::locks;
use crate::team::api::tests::tool_server::{Run, opened, read_at};

type Test = Result<(), Box<dyn Error>>;

const WORK: &str = "tidewater";
const CONVERSATION: &str = "conversation";

/// A fake `claude` that answers every line of its stdin. What it does comes from files beside it: the mode
/// (`reply`, `hold`, `crash-once`, or `deaf`, which reads nothing), the `system/init` it says, and whether its answers fill
/// the context.
const SCRIPT: &str = r#"#!/bin/sh
dir=$(dirname "$0")
echo "$$" >> "$dir/pids"
echo "$*" >> "$dir/arguments"
echo "$VIVARIUM_MCP_TOKEN" >> "$dir/tokens"
cat "$dir/init"
echo
[ "$(cat "$dir/mode")" = deaf ] && exec sleep 40
while IFS= read -r line; do
  echo "$line" >> "$dir/stdin"
  case "$line" in
    *'"subtype":"interrupt"'*)
      echo '{"type":"result","subtype":"error_during_execution","is_error":true}'
      continue ;;
  esac
  mode=$(cat "$dir/mode")
  if [ "$mode" = crash-once ] && [ ! -e "$dir/crashed" ]; then
    : > "$dir/crashed"
    echo '{"type":"stream_event","event":{"delta":{"type":"text_delta","text":"a half"}}}'
    exit 1
  fi
  if [ "$mode" = hold ]; then
    echo '{"type":"stream_event","event":{"delta":{"type":"text_delta","text":"started"}}}'
    continue
  fi
  usage=0
  [ "$mode" = grow ] && usage=130000
  echo '{"type":"stream_event","event":{"delta":{"type":"text_delta","text":"Respuesta"}}}'
  echo '{"type":"assistant","message":{"content":[{"type":"text","text":"Respuesta"}],"usage":{"input_tokens":1,"cache_creation_input_tokens":0,"cache_read_input_tokens":'$usage'}}}'
  echo '{"type":"result","subtype":"success","is_error":false,"result":"Respuesta"}'
done
"#;

const INIT: &str = r#"{"type":"system","subtype":"init","model":"fake","mcp_servers":[{"name":"vivarium","status":"connected"}],"tools":["mcp__vivarium__read_branch"],"plugins":[]}"#;

struct Fixture {
    folder: tempfile::TempDir,
    run: Run,
    sessions: Arc<Sessions>,
    runtime: tokio::runtime::Runtime,
    /// The stable layer the next reply asks for.
    system: std::cell::RefCell<Option<String>>,
    /// The model flags of the chat the next reply asks for.
    tuning: std::cell::RefCell<Vec<String>>,
    /// The foreign tools each reply was told of, in order.
    unknown: std::cell::RefCell<Vec<Vec<String>>>,
}

/// What a reply reported: its text, and each time it began again.
#[derive(Debug, Default, PartialEq)]
struct Heard {
    text: String,
    restarts: usize,
    stage: Option<ChatStage>,
}

fn fixture(idle: Duration) -> Result<Fixture, Box<dyn Error>> {
    let folder = tempfile::tempdir()?;
    let script = folder.path().join("claude");
    fs::write(&script, SCRIPT)?;
    fs::set_permissions(&script, fs::Permissions::from_mode(0o700))?;
    fs::write(folder.path().join("init"), INIT)?;
    fs::write(folder.path().join("mode"), "reply")?;
    Ok(Fixture {
        folder,
        run: opened()?,
        sessions: Arc::new(Sessions::new(idle)),
        runtime: tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?,
        system: std::cell::RefCell::new(None),
        tuning: std::cell::RefCell::new(Vec::new()),
        unknown: std::cell::RefCell::new(Vec::new()),
    })
}

impl Fixture {
    fn file(&self, name: &str) -> std::path::PathBuf {
        self.folder.path().join(name)
    }

    fn set(&self, name: &str, value: &str) -> std::io::Result<()> {
        fs::write(self.file(name), value)
    }

    fn lines(&self, name: &str) -> Vec<String> {
        fs::read_to_string(self.file(name))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn pids(&self) -> Vec<u32> {
        self.lines("pids")
            .iter()
            .filter_map(|pid| pid.parse().ok())
            .collect()
    }

    /// The questions the process was asked, as the text of each message.
    fn asked(&self) -> Vec<String> {
        self.lines("stdin")
            .iter()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter(|message| message["type"] == "user")
            .filter_map(|message| message["message"]["content"].as_str().map(str::to_owned))
            .collect()
    }

    /// What the tools of the last process answer to `list_branches`.
    fn branches(&self) -> Result<String, Box<dyn Error>> {
        let (launches, tokens) = (self.lines("arguments"), self.lines("tokens"));
        let launch = launches.last().ok_or("no process")?;
        let token = tokens.last().ok_or("no token")?;
        let url = launch.split(r#""url":""#).nth(1);
        let url = url.and_then(|rest| rest.split('"').next());
        let read = read_at(url.ok_or("no tools")?, token, "list_branches");
        self.runtime.block_on(read)
    }

    /// What a process has to have been started with to answer the next question.
    fn layer(&self, server: &Vivarium) -> u64 {
        fingerprint(
            server,
            self.system.borrow().as_deref(),
            &self.tuning.borrow(),
        )
    }

    /// Whether the process that has seen everything up to `after` is there for the next question.
    fn goes_on_from(&self, after: &str) -> bool {
        let layer = self.run.tools().map(|server| self.layer(&server));
        layer.is_some_and(|layer| {
            self.sessions
                .reusable(&key(WORK, CONVERSATION), Some(after), layer)
        })
    }

    fn ask(&self, turn: &str, after: Option<&str>) -> Result<Heard, Box<dyn Error>> {
        self.ask_until(turn, after, &CancellationToken::new(), |_| false)
    }

    /// A reply that is stopped as soon as `stopping` says so of the text so far.
    fn ask_until(
        &self,
        turn: &str,
        after: Option<&str>,
        stop: &CancellationToken,
        stopping: impl Fn(&str) -> bool,
    ) -> Result<Heard, Box<dyn Error>> {
        let (events, inbox) = unbounded_channel();
        let server = self.run.tools().ok_or("no tools")?;
        let job = Job {
            launch: Launch::new(self.file("claude"), OsStr::new("/usr/bin:/bin")),
            layer: self.layer(&server),
            server,
            scope: Arc::new(Scope::for_test("branches/part-2.md", "turn")),
            turn: Turn {
                prompt: format!("the whole conversation up to {turn}"),
                system: self.system.borrow().clone(),
                tuning: self.tuning.borrow().clone(),
            },
            follows: Follows {
                work: WORK.to_owned(),
                conversation: CONVERSATION.to_owned(),
                turn: turn.to_owned(),
                after: after.map(str::to_owned),
                next: format!("only {turn}"),
            },
            stop: stop.clone(),
            events,
        };
        let mut heard = Heard::default();
        heard.stage = self.runtime.block_on(self.sessions.reply(
            &key(WORK, CONVERSATION),
            job,
            inbox,
            &mut |output| {
                match output {
                    ChatOutput::Text(text) => heard.text.push_str(text),
                    ChatOutput::Restart => {
                        heard.restarts += 1;
                        heard.text.clear();
                    }
                    ChatOutput::Unknown(tools) => self.unknown.borrow_mut().push(tools),
                    _ => {}
                }
                if stopping(&heard.text) {
                    stop.cancel();
                }
            },
        ));
        Ok(heard)
    }
}

fn running(pid: u32) -> bool {
    i32::try_from(pid)
        .ok()
        .and_then(rustix::process::Pid::from_raw)
        .is_some_and(|pid| rustix::process::test_kill_process(pid).is_ok())
}

fn eventually(mut check: impl FnMut() -> bool) -> bool {
    let until = Instant::now() + Duration::from_secs(20);
    while Instant::now() < until {
        if check() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    false
}

fn done(text: &str) -> Heard {
    Heard {
        text: text.to_owned(),
        restarts: 0,
        stage: Some(ChatStage::Done),
    }
}

#[test]
fn the_launch_is_the_restricted_one_with_the_fixed_layer_and_the_conversation_on_stdin() {
    let arguments = process::arguments(
        SocketAddr::from(([127, 0, 0, 1], 32123)),
        (
            Some(std::path::Path::new("/private/tmp/x/system-prompt.md")),
            &[],
        ),
    );
    let expected = [
        "-p",
        "--output-format",
        "stream-json",
        "--verbose",
        "--strict-mcp-config",
        "--mcp-config",
        r#"{"mcpServers":{"vivarium":{"headers":{"Authorization":"Bearer ${VIVARIUM_MCP_TOKEN}"},"type":"http","url":"http://127.0.0.1:32123/mcp"}}}"#,
        "--setting-sources=",
        "--settings",
        r#"{"disableAllHooks":true,"autoMemoryEnabled":false}"#,
        "--tools",
        "",
        "--allowedTools",
        "mcp__vivarium__*",
        "--permission-mode",
        "dontAsk",
        "--no-session-persistence",
        "--append-system-prompt-file",
        "/private/tmp/x/system-prompt.md",
        "--include-partial-messages",
        "--input-format",
        "stream-json",
    ];
    assert_eq!(arguments, expected);
}

#[test]
fn a_question_and_an_interruption_are_the_lines_stream_json_takes() -> Test {
    let question: serde_json::Value = serde_json::from_str(&process::user_message("¿Qué falla?"))?;
    assert_eq!(
        question,
        serde_json::json!({
            "type": "user",
            "message": {"role": "user", "content": "¿Qué falla?"},
            "parent_tool_use_id": null,
        })
    );
    assert!(process::user_message("a\nb").matches('\n').count() == 1);
    let stop: serde_json::Value = serde_json::from_str(&process::interrupt_request(2))?;
    assert_eq!(
        stop,
        serde_json::json!({
            "type": "control_request",
            "request_id": "vivarium-interrupt-2",
            "request": {"subtype": "interrupt"},
        })
    );
    Ok(())
}

#[test]
fn the_second_message_of_a_conversation_reuses_the_process_and_sends_only_the_question() -> Test {
    let fixture = fixture(IDLE)?;
    assert_eq!(fixture.ask("t1", None)?, done("Respuesta"));
    assert_eq!(fixture.ask("t2", Some("t1"))?, done("Respuesta"));
    assert_eq!(fixture.pids().len(), 1, "one process for the conversation");
    assert_eq!(
        fixture.asked(),
        ["the whole conversation up to t1", "only t2"]
    );
    let arguments = fixture.lines("arguments");
    assert!(arguments[0].contains("--input-format stream-json"));
    assert!(arguments[0].contains("--no-session-persistence"));
    Ok(())
}

#[test]
fn a_process_that_has_missed_a_turn_is_replaced_by_one_that_starts_from_the_transcript() -> Test {
    let fixture = fixture(IDLE)?;
    fixture.ask("t1", None)?;
    // The turn between was answered another way (Codex, a retry): this process has not seen it.
    fixture.ask("t3", Some("t2"))?;
    let pids = fixture.pids();
    assert_eq!(pids.len(), 2);
    assert!(eventually(|| !running(pids[0])), "the old process ended");
    assert_eq!(
        fixture.asked(),
        [
            "the whole conversation up to t1",
            "the whole conversation up to t3"
        ]
    );
    Ok(())
}

#[test]
fn a_process_that_dies_mid_reply_is_replaced_from_the_transcript_and_the_reply_starts_over() -> Test
{
    let fixture = fixture(IDLE)?;
    fixture.ask("t1", None)?;
    fixture.set("mode", "crash-once")?;
    let heard = fixture.ask("t2", Some("t1"))?;
    assert_eq!(
        heard,
        Heard {
            text: "Respuesta".to_owned(),
            restarts: 1,
            stage: Some(ChatStage::Done)
        }
    );
    assert_eq!(fixture.pids().len(), 2);
    assert_eq!(
        fixture.asked(),
        [
            "the whole conversation up to t1",
            "only t2",
            "the whole conversation up to t2"
        ]
    );
    Ok(())
}

#[test]
fn a_process_that_cannot_start_or_dies_on_its_first_reply_leaves_the_reply_to_the_turn_by_turn_run()
-> Test {
    let fixture = fixture(IDLE)?;
    fs::remove_file(fixture.file("claude"))?;
    let heard = fixture.ask("t1", None)?;
    assert_eq!(heard.stage, None);
    assert_eq!(heard.restarts, 1, "the reply begins again turn by turn");
    // A process that dies after it began the reply it was started for fails that reply: nothing starts again.
    let fixture = self::fixture(IDLE)?;
    fixture.set("mode", "crash-once")?;
    let heard = fixture.ask("t1", None)?;
    assert_eq!(
        heard,
        Heard {
            text: "a half".to_owned(),
            restarts: 0,
            stage: Some(ChatStage::Error)
        }
    );
    assert_eq!(fixture.pids().len(), 1);
    Ok(())
}

#[test]
fn stopping_a_reply_interrupts_it_and_the_next_message_goes_to_the_same_process() -> Test {
    let fixture = fixture(IDLE)?;
    fixture.set("mode", "hold")?;
    let stop = CancellationToken::new();
    let stopped = fixture.ask_until("t1", None, &stop, |text| text.contains("started"))?;
    assert_eq!(stopped.stage, Some(ChatStage::Stopped));
    assert_eq!(
        stopped.text, "started",
        "what was said before the stop stays"
    );
    fixture.set("mode", "reply")?;
    assert_eq!(fixture.ask("t2", Some("t1"))?, done("Respuesta"));
    assert_eq!(fixture.pids().len(), 1, "the interruption kept the process");
    assert!(
        fixture
            .lines("stdin")
            .iter()
            .any(|line| line.contains(r#""subtype":"interrupt""#))
    );
    assert_eq!(
        fixture.asked(),
        ["the whole conversation up to t1", "only t2"]
    );
    Ok(())
}

/// Asks a process that never reads something longer than the pipe to it holds, and does `then` once it is there. How the reply
/// ended, and whether everything went on without waiting for the process to end by itself.
fn asked_of_a_deaf_process(
    fixture: &Fixture,
    then: impl FnOnce(&Sessions, &CancellationToken) + Send + 'static,
) -> Result<Heard, Box<dyn Error>> {
    fixture.set("mode", "deaf")?;
    let stop = CancellationToken::new();
    let (sessions, stopping, pids) = (fixture.sessions.clone(), stop.clone(), fixture.file("pids"));
    let began = Instant::now();
    let ending = std::thread::spawn(move || {
        eventually(|| fs::read_to_string(&pids).is_ok_and(|text| text.ends_with('\n')));
        then(&sessions, &stopping);
    });
    let heard = fixture.ask_until(&"t".repeat(1 << 20), None, &stop, |_| false)?;
    ending.join().map_err(|_| "it panicked")?;
    let pid = fixture.pids()[0];
    assert!(eventually(|| !running(pid)), "the process ended");
    assert!(
        began.elapsed() < Duration::from_secs(20),
        "it was waited for"
    );
    Ok(heard)
}

#[test]
fn a_reply_is_stopped_while_the_process_does_not_read_and_the_next_one_is_answered() -> Test {
    let fixture = fixture(IDLE)?;
    let heard = asked_of_a_deaf_process(&fixture, |_, stop| stop.cancel())?;
    assert_eq!(heard.stage, Some(ChatStage::Stopped));
    fixture.set("mode", "reply")?;
    assert_eq!(fixture.ask("t2", None)?, done("Respuesta"));
    Ok(())
}

#[test]
fn quitting_does_not_wait_for_a_process_that_does_not_read() -> Test {
    let fixture = fixture(IDLE)?;
    let heard = asked_of_a_deaf_process(&fixture, |sessions, _| sessions.shutdown())?;
    assert_eq!(heard.stage, Some(ChatStage::Stopped));
    Ok(())
}

#[test]
fn a_reply_stopped_before_it_starts_sends_nothing() -> Test {
    let fixture = fixture(IDLE)?;
    let stop = CancellationToken::new();
    stop.cancel();
    let heard = fixture.ask_until("t1", None, &stop, |_| false)?;
    assert_eq!(heard.stage, Some(ChatStage::Stopped));
    assert!(fixture.pids().is_empty());
    Ok(())
}

#[test]
fn a_conversation_that_goes_quiet_loses_its_process_and_the_next_message_starts_from_the_transcript()
-> Test {
    let fixture = fixture(Duration::from_millis(600))?;
    fixture.ask("t1", None)?;
    let first = fixture.pids()[0];
    assert!(eventually(|| !running(first)), "the idle process ended");
    assert!(
        eventually(|| !fixture.goes_on_from("t1")),
        "the quiet conversation is no longer reusable"
    );
    fixture.ask("t2", Some("t1"))?;
    let expected = [
        "the whole conversation up to t1",
        "the whole conversation up to t2",
    ];
    assert!(
        eventually(|| fixture.pids().len() == 2 && fixture.asked() == expected),
        "a new process started and was asked the whole conversation: {:?} {:?}",
        fixture.pids(),
        fixture.asked()
    );
    Ok(())
}

/// The next message can come while the process of a quiet conversation is ending: it starts one of its own.
#[test]
fn a_message_that_comes_as_a_quiet_conversation_ends_is_answered_by_a_new_process() -> Test {
    let fixture = fixture(Duration::from_millis(200))?;
    for turn in 1..=5 {
        let after = format!("t{turn}");
        fixture.ask(&after, None)?;
        let held = fixture.layer(&fixture.run.tools().ok_or("no tools")?);
        let until = Instant::now() + Duration::from_secs(20);
        // Asked as soon as it says it is no longer there, which is before its process has ended.
        while fixture
            .sessions
            .reusable(&key(WORK, CONVERSATION), Some(&after), held)
        {
            assert!(Instant::now() < until, "the conversation goes quiet");
            std::thread::yield_now();
        }
        let next = format!("after t{turn}");
        assert_eq!(fixture.ask(&next, Some(&after))?, done("Respuesta"));
        fixture.sessions.close(WORK, CONVERSATION);
    }
    Ok(())
}

#[test]
fn closing_the_conversation_ends_its_process() -> Test {
    let fixture = fixture(IDLE)?;
    fixture.ask("t1", None)?;
    let pid = fixture.pids()[0];
    assert!(running(pid));
    fixture.sessions.close(WORK, CONVERSATION);
    assert!(eventually(|| !running(pid)));
    fixture.sessions.shutdown();
    Ok(())
}

#[test]
fn quitting_ends_every_process() -> Test {
    let fixture = fixture(IDLE)?;
    fixture.ask("t1", None)?;
    let pid = fixture.pids()[0];
    fixture.sessions.shutdown();
    assert!(!running(pid), "shutdown waits for the process to end");
    assert!(
        !fixture
            .sessions
            .submit(&key(WORK, "another"), Box::new(job_for(&fixture)?))
    );
    Ok(())
}

fn job_for(fixture: &Fixture) -> Result<Job, Box<dyn Error>> {
    let (events, _inbox) = unbounded_channel();
    let server = fixture.run.tools().ok_or("no tools")?;
    Ok(Job {
        launch: Launch::new(fixture.file("claude"), OsStr::new("/usr/bin:/bin")),
        layer: fixture.layer(&server),
        server,
        scope: Arc::new(Scope::for_test("branches/part-2.md", "turn")),
        turn: Turn {
            prompt: "first".to_owned(),
            ..Turn::default()
        },
        follows: Follows {
            work: WORK.to_owned(),
            conversation: CONVERSATION.to_owned(),
            turn: "t".to_owned(),
            after: None,
            next: "next".to_owned(),
        },
        stop: CancellationToken::new(),
        events,
    })
}

#[test]
fn a_conversation_that_fills_the_context_starts_over_from_the_transcript() -> Test {
    let fixture = fixture(IDLE)?;
    fixture.set("mode", "grow")?;
    fixture.ask("t1", None)?;
    fixture.set("mode", "reply")?;
    fixture.ask("t2", Some("t1"))?;
    assert_eq!(fixture.pids().len(), 2);
    assert_eq!(
        fixture.asked(),
        [
            "the whole conversation up to t1",
            "the whole conversation up to t2"
        ]
    );
    Ok(())
}

#[test]
fn a_launch_that_lists_anything_but_vivarium_ends_the_session() -> Test {
    for bad in [
        r#"{"type":"system","subtype":"init","mcp_servers":[{"name":"vivarium","status":"connected"}],"tools":["mcp__vivarium__read_branch","Bash"],"plugins":[]}"#,
        r#"{"type":"system","subtype":"init","mcp_servers":[{"name":"vivarium","status":"connected"},{"name":"other","status":"connected"}],"tools":[],"plugins":[]}"#,
        r#"{"type":"system","subtype":"init","mcp_servers":[{"name":"vivarium","status":"connected"}],"tools":[],"plugins":[{"name":"extra","path":"/x"}]}"#,
    ] {
        let fixture = fixture(IDLE)?;
        fixture.set("init", bad)?;
        let heard = fixture.ask("t1", None)?;
        assert_eq!(heard.stage, Some(ChatStage::LaunchRefused), "{bad}");
        assert!(
            eventually(|| !running(fixture.pids()[0])),
            "the process ended"
        );
        assert!(!fixture.goes_on_from("t1"));
    }
    Ok(())
}

#[test]
fn the_context_a_request_used_is_what_it_read_wrote_and_cached() {
    let usage = serde_json::json!({
        "input_tokens": 3,
        "cache_creation_input_tokens": 40,
        "cache_read_input_tokens": 500,
    });
    assert_eq!(process::context_tokens(&usage), Some(543));
    assert_eq!(
        process::context_tokens(&serde_json::json!({"input_tokens": 9})),
        Some(9)
    );
    assert_eq!(process::context_tokens(&serde_json::json!({})), None);
}

#[test]
fn only_a_conversation_of_this_work_keeps_its_process_when_another_work_opens() -> Test {
    let fixture = fixture(IDLE)?;
    fixture.ask("t1", None)?;
    let pid = fixture.pids()[0];
    fixture.sessions.close_other_than(WORK);
    assert!(running(pid));
    fixture.sessions.close_other_than("another-work");
    assert!(eventually(|| !running(pid)));
    Ok(())
}

#[test]
fn a_launch_that_lists_a_harmless_built_in_still_answers() -> Test {
    let fixture = fixture(IDLE)?;
    fixture.set(
        "init",
        r#"{"type":"system","subtype":"init","mcp_servers":[{"name":"vivarium","status":"connected"}],"tools":["mcp__vivarium__read_branch","EndConversation"],"plugins":[]}"#,
    )?;
    assert_eq!(fixture.ask("t1", None)?, done("Respuesta"));
    Ok(())
}

#[test]
fn a_change_to_the_stable_layer_replaces_the_process_at_the_next_message() -> Test {
    let fixture = fixture(IDLE)?;
    *fixture.system.borrow_mut() = Some("identity v1".to_owned());
    fixture.ask("t1", None)?;
    assert!(fixture.goes_on_from("t1"));
    // The same layer goes on with the same process; another one starts from the transcript.
    fixture.ask("t2", Some("t1"))?;
    *fixture.system.borrow_mut() = Some("identity v2".to_owned());
    assert!(!fixture.goes_on_from("t2"));
    fixture.ask("t3", Some("t2"))?;
    assert_eq!(fixture.pids().len(), 2);
    assert_eq!(
        fixture.asked(),
        [
            "the whole conversation up to t1",
            "only t2",
            "the whole conversation up to t3"
        ]
    );
    Ok(())
}

#[test]
fn other_words_of_the_work_replace_the_process_and_its_tools_at_the_next_message() -> Test {
    let fixture = fixture(IDLE)?;
    fixture.ask("t1", None)?;
    fixture.ask("t2", Some("t1"))?;
    assert_eq!(fixture.pids().len(), 1, "nothing of the work changed");
    fixture.run.call_parts("Entrega")?;
    fixture.ask("t3", Some("t2"))?;
    assert_eq!(fixture.asked()[2], "the whole conversation up to t3");
    let parts = fixture.branches()?;
    assert!(parts.contains("Entrega (II)"), "{parts}");
    Ok(())
}

#[test]
fn a_change_to_the_chats_model_replaces_the_process_at_the_next_message() -> Test {
    let fixture = fixture(IDLE)?;
    fixture.ask("t1", None)?;
    assert!(fixture.goes_on_from("t1"));
    // The same flags go on with the same process; other ones start another from the transcript.
    fixture.ask("t2", Some("t1"))?;
    *fixture.tuning.borrow_mut() = vec!["--model".to_owned(), "opus".to_owned()];
    assert!(!fixture.goes_on_from("t2"));
    fixture.ask("t3", Some("t2"))?;
    assert_eq!(fixture.pids().len(), 2);
    Ok(())
}

#[test]
fn a_conversation_that_goes_quiet_is_a_natural_close_and_a_closed_one_is_not() -> Test {
    let fixture = fixture(Duration::from_millis(400))?;
    let ended = Arc::new(Mutex::new(Vec::<(String, String)>::new()));
    let seen = ended.clone();
    fixture
        .sessions
        .when_idle(Arc::new(move |work: &str, conversation: &str| {
            locks::lock(&seen).push((work.to_owned(), conversation.to_owned()));
        }));
    // Looked at while it answers: it can go quiet at any moment after that.
    let live = std::cell::RefCell::new(Vec::new());
    fixture.ask_until("t1", None, &CancellationToken::new(), |_| {
        *live.borrow_mut() = fixture.sessions.live();
        false
    })?;
    assert_eq!(
        live.into_inner(),
        [(WORK.to_owned(), CONVERSATION.to_owned())]
    );
    assert!(
        eventually(|| locks::lock(&ended).len() == 1),
        "the quiet conversation was told"
    );
    assert_eq!(
        locks::lock(&ended)[0],
        (WORK.to_owned(), CONVERSATION.to_owned())
    );
    let fixture = self::fixture(IDLE)?;
    let told = Arc::new(Mutex::new(0));
    let count = told.clone();
    fixture
        .sessions
        .when_idle(Arc::new(move |_: &str, _: &str| {
            *locks::lock(&count) += 1;
        }));
    fixture.ask("t1", None)?;
    let pid = fixture.pids()[0];
    fixture.sessions.close(WORK, CONVERSATION);
    assert!(eventually(|| !running(pid)));
    fixture.sessions.shutdown();
    assert_eq!(
        *locks::lock(&told),
        0,
        "closing and quitting are told elsewhere"
    );
    Ok(())
}

#[test]
fn every_reply_of_a_live_process_names_the_tools_its_launch_listed_that_are_not_vivarium() -> Test {
    let fixture = fixture(IDLE)?;
    fixture.set(
        "init",
        r#"{"type":"system","subtype":"init","mcp_servers":[{"name":"vivarium","status":"connected"}],"tools":["mcp__vivarium__read_branch","EndConversation"],"plugins":[]}"#,
    )?;
    fixture.ask("t1", None)?;
    fixture.ask("t2", Some("t1"))?;
    assert_eq!(
        fixture.pids().len(),
        1,
        "the second reply reused the process"
    );
    let told = fixture.unknown.borrow().clone();
    assert_eq!(
        told,
        [
            vec!["EndConversation".to_owned()],
            vec!["EndConversation".to_owned()]
        ]
    );
    Ok(())
}
