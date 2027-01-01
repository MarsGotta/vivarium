use std::error::Error;
use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Duration;

use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use super::*;
use crate::team::assistants::effort::Effort::{High, Low, Max, Medium, Ultra, Xhigh};
use crate::team::assistants::{claude, codex, process};

type Tested = Result<(), Box<dyn Error>>;

const CLAUDE_SAMPLE: &str =
    include_str!("../../../../../../fixtures/model-lists/claude-initialize.json");
const CODEX_SAMPLE: &str =
    include_str!("../../../../../../fixtures/model-lists/codex-model-list.json");

/// A tool that is a shell script: what it prints is what the real one would.
struct Fake(tempfile::TempDir);

impl Fake {
    fn new(script: &str) -> Result<Self, Box<dyn Error>> {
        let folder = tempfile::tempdir()?;
        let tool = folder.path().join("tool");
        std::fs::write(&tool, format!("#!/bin/sh\n{script}\n"))?;
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o700))?;
        Ok(Self(folder))
    }

    /// Answers each line it reads with the next of `replies`.
    fn answering(replies: &[&str]) -> Result<Self, Box<dyn Error>> {
        let fake = Self::new(
            r#"dir=${0%/*}
while read -r line; do
  printf '%s\n' "$line" >> "$dir/heard"
  case $line in *'"method":"initialized"'*) continue;; esac
  n=$((n+1))
  cat "$dir/reply-$n" 2>/dev/null
done"#,
        )?;
        for (at, reply) in replies.iter().enumerate() {
            std::fs::write(fake.0.path().join(format!("reply-{}", at + 1)), reply)?;
        }
        Ok(fake)
    }

    fn command(&self) -> Command {
        process::command(self.0.path().join("tool"), OsStr::new("/usr/bin:/bin"))
    }

    fn heard(&self) -> String {
        std::fs::read_to_string(self.0.path().join("heard")).unwrap_or_default()
    }

    async fn ask(&self, tool: Model) -> Vec<ListedModel> {
        self.listed(tool).await.models
    }

    async fn listed(&self, tool: Model) -> Listed {
        ask(
            self.command(),
            tool,
            &CancellationToken::new(),
            Duration::from_secs(5),
        )
        .await
    }
}

/// A sample on one line, as the tool writes it, answering the request the app makes.
fn line(sample: &str, key: &str, id: Value) -> Result<String, Box<dyn Error>> {
    let mut reply: Value = serde_json::from_str(sample)?;
    match key {
        "claude" => reply["response"]["request_id"] = id,
        _ => reply["id"] = id,
    }
    Ok(format!("{reply}\n"))
}

fn claude_line(sample: &str) -> Result<String, Box<dyn Error>> {
    line(sample, "claude", json!(REQUEST))
}

fn ids(list: &[ListedModel]) -> Vec<&str> {
    list.iter().map(|model| model.id.as_str()).collect()
}

fn listed(id: &str, name: &str, earlier: bool) -> ListedModel {
    ListedModel {
        id: id.to_owned(),
        name: name.to_owned(),
        earlier,
        efforts: Some(match id.starts_with("gpt") {
            true => vec![Low, Medium, High, Xhigh, Max, Ultra],
            false => vec![Low, Medium, High, Xhigh, Max],
        }),
    }
}

fn efforts<'a>(list: &'a [ListedModel], id: &str) -> Option<&'a [Effort]> {
    list.iter().find(|model| model.id == id)?.efforts.as_deref()
}

#[tokio::test]
async fn claude_gives_its_models_with_the_earlier_ones_and_without_the_default() -> Tested {
    let fake = Fake::answering(&[&claude_line(CLAUDE_SAMPLE)?])?;
    let list = fake.ask(Model::Claude).await;
    assert_eq!(list.first(), Some(&listed("opus", "Opus 5.6", false)));
    assert_eq!(list.len(), 14);
    assert!(!ids(&list).contains(&"default"));
    assert!(list.contains(&listed("claude-opus-5-5", "Opus 5.5", true)));
    assert_eq!(
        fake.heard().trim(),
        r#"{"request":{"subtype":"initialize"},"request_id":"vivarium-models","type":"control_request"}"#
    );
    Ok(())
}

#[tokio::test]
async fn codex_gives_its_models_after_the_initialize_and_no_thread_is_started() -> Tested {
    let fake = Fake::answering(&[
        "{\"id\":1,\"result\":{\"userAgent\":\"x\"}}\n",
        &line(CODEX_SAMPLE, "codex", json!(2))?,
    ])?;
    let list = fake.ask(Model::Codex).await;
    assert_eq!(
        list.first(),
        Some(&listed("gpt-6.3-astra", "GPT-6.3-Astra", false))
    );
    assert_eq!(list.len(), 9);
    let heard = fake.heard();
    let methods: Vec<Value> = heard
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).map(|sent| sent["method"].clone()))
        .collect::<Result<_, _>>()?;
    assert_eq!(methods, ["initialize", "initialized", "model/list"]);
    Ok(())
}

#[tokio::test]
async fn codex_pages_are_followed_and_hidden_models_left_out() -> Tested {
    let fake = Fake::answering(&[
        "{\"id\":1,\"result\":{}}\n",
        "{\"method\":\"note\",\"id\":2}\n{\"id\":2,\"result\":{\"data\":[{\"model\":\"gpt-a\",\"displayName\":\"A\"},{\"model\":\"gpt-h\",\"displayName\":\"H\",\"hidden\":true}],\"nextCursor\":\"c1\"}}\n",
        "{\"id\":3,\"result\":{\"data\":[{\"model\":\"gpt-a\",\"displayName\":\"A again\"},{\"model\":\"gpt-b\",\"displayName\":\"B\"}]}}\n",
    ])?;
    assert_eq!(ids(&fake.ask(Model::Codex).await), ["gpt-a", "gpt-b"]);
    assert!(fake.heard().contains(r#""cursor":"c1""#));
    Ok(())
}

#[tokio::test]
async fn hostile_entries_are_left_out_and_the_list_has_a_limit() -> Tested {
    let mut models: Vec<Value> = [
        ("--dangerously-skip-permissions", "Flag"),
        ("-opus", "Flag"),
        ("opus sneaky", "Space"),
        ("gpt-5", "Another tool's"),
        ("default", "Default"),
        ("claude", "Word"),
        ("sonnet", "Bell\u{7}"),
        ("haiku", "Turned\u{202e}"),
        ("fable", " "),
    ]
    .iter()
    .map(|(value, name)| json!({"value": value, "displayName": name}))
    .collect();
    models.push(json!({"value": "opus", "displayName": "x".repeat(61)}));
    models.push(json!(7));
    models.extend((0..10_000).map(|n| json!({"value": format!("claude-{n}"), "displayName": "M"})));
    let reply = json!({"type": "control_response", "response": {"request_id": REQUEST, "response": {"models": models}}});
    let list = Fake::answering(&[&format!("{reply}\n")])?
        .ask(Model::Claude)
        .await;
    assert_eq!(list.len(), ENTRIES);
    assert_eq!(
        list.first().map(|model| model.id.as_str()),
        Some("claude-0")
    );
    Ok(())
}

#[tokio::test]
async fn broken_output_an_error_and_a_process_that_ends_give_nothing() -> Tested {
    for script in [
        "exit 3",
        "true",
        "echo '{not json'",
        "printf '\\377\\376\\n'",
        r#"echo '{"type":"control_response","response":{"subtype":"error","request_id":"vivarium-models","error":"old"}}'"#,
        r#"echo '{"id":1,"error":{"message":"unknown method"}}'"#,
        "head -c 6000000 /dev/zero",
    ] {
        let fake = Fake::new(script)?;
        for tool in [Model::Claude, Model::Codex] {
            assert!(fake.ask(tool).await.is_empty(), "{script}");
        }
    }
    Ok(())
}

#[tokio::test]
async fn silence_ends_at_the_limit_and_the_process_is_gone() -> Tested {
    let fake = Fake::new(r#"echo $$ > "${0%/*}/pid"; exec sleep 30"#)?;
    let list = ask(
        fake.command(),
        Model::Claude,
        &CancellationToken::new(),
        Duration::from_millis(500),
    )
    .await;
    assert!(list.models.is_empty());
    let pid = std::fs::read_to_string(fake.0.path().join("pid"))?;
    let alive = std::process::Command::new("kill")
        .args(["-0", pid.trim()])
        .stderr(Stdio::null())
        .status()?;
    assert!(!alive.success(), "the process was ended and waited for");
    Ok(())
}

#[tokio::test]
async fn the_account_is_in_nothing_the_list_holds() -> Tested {
    let mut reply: Value = serde_json::from_str(CLAUDE_SAMPLE)?;
    reply["response"]["request_id"] = json!(REQUEST);
    reply["response"]["response"]["account"] =
        json!({"email": "autora@example.test", "organization": "Secreta"});
    let fake = Fake::answering(&[&format!("{reply}\n")])?;
    let list = fake.ask(Model::Claude).await;
    let shown = format!("{list:?}{}", serde_json::to_string(&list)?);
    assert!(!list.is_empty());
    assert!(!shown.contains("example.test") && !shown.contains("Secreta"));
    Ok(())
}

#[tokio::test]
async fn a_list_is_asked_once_and_again_after_the_tool_is_checked() {
    let shelf = Shelf::default();
    let one = Listed {
        models: vec![listed("opus", "Opus", false)],
        own: None,
    };
    assert_eq!(shelf.list(async { one.clone() }).await, one);
    assert_eq!(shelf.list(async { Listed::default() }).await, one, "kept");
    assert_eq!(shelf.peek(), one);
    shelf.forget();
    assert_eq!(shelf.peek(), Listed::default(), "peeking asks nothing");
    assert!(
        shelf
            .list(async { Listed::default() })
            .await
            .models
            .is_empty()
    );
    // A list asked before a check does not stay after it.
    shelf.forget();
    let late = shelf.list(async {
        shelf.forget();
        one.clone()
    });
    assert_eq!(late.await, one);
    assert!(
        shelf
            .list(async { Listed::default() })
            .await
            .models
            .is_empty()
    );
}

#[tokio::test]
async fn each_model_of_the_samples_carries_its_levels_and_each_tool_its_own_choices() -> Tested {
    let claude = Fake::answering(&[&claude_line(CLAUDE_SAMPLE)?])?
        .listed(Model::Claude)
        .await;
    let codex = Fake::answering(&[
        "{\"id\":1,\"result\":{}}\n",
        &line(CODEX_SAMPLE, "codex", json!(2))?,
    ])?
    .listed(Model::Codex)
    .await;
    let known = catalogue(claude, codex);
    let all = [Low, Medium, High, Xhigh, Max];
    assert_eq!(known.admitted(Model::Claude, None), Some(all.as_slice()));
    let haiku = known.admitted(Model::Claude, Some("claude-haiku-4-5-20251001"));
    assert_eq!(haiku, Some([].as_slice()), "a model without effort");
    let opus = known.admitted(Model::Claude, Some("claude-opus-4-6"));
    assert_eq!(opus, Some([Low, Medium, High, Max].as_slice()));
    assert_eq!(
        known.admitted(Model::Codex, None),
        efforts(&known.codex, "gpt-6.3-astra")
    );
    assert_eq!(efforts(&known.codex, "gpt-6-luna"), Some(all.as_slice()));
    assert_eq!(known.admitted(Model::Claude, Some("claude-unheard")), None);
    Ok(())
}

#[tokio::test]
async fn a_level_this_app_does_not_know_is_left_out_and_an_old_codex_says_none() -> Tested {
    let fake = Fake::answering(&[
        "{\"id\":1,\"result\":{}}\n",
        "{\"id\":2,\"result\":{\"data\":[{\"model\":\"gpt-a\",\"displayName\":\"A\",\"supportedReasoningEfforts\":[{\"reasoningEffort\":\"turbo\"},{\"reasoningEffort\":\"high\"},{\"reasoningEffort\":\"low\"},{\"reasoningEffort\":7}]},{\"model\":\"gpt-b\",\"displayName\":\"B\"}]}}\n",
    ])?;
    let list = fake.ask(Model::Codex).await;
    assert_eq!(efforts(&list, "gpt-a"), Some([Low, High].as_slice()));
    assert_eq!(efforts(&list, "gpt-b"), None);
    Ok(())
}

fn environment(command: &Command) -> Vec<String> {
    command
        .as_std()
        .get_envs()
        .filter(|(_, value)| value.is_some())
        .map(|(name, _)| name.to_string_lossy().into_owned())
        .filter(|name| !["HOME", "USER", "LANG", "TMPDIR"].contains(&name.as_str()))
        .collect()
}

fn arguments(command: &Command) -> Vec<String> {
    command
        .as_std()
        .get_args()
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect()
}

fn base() -> Command {
    process::command("tool", OsStr::new("/usr/bin"))
}

#[test]
fn claude_is_asked_as_closed_as_a_run_and_with_no_session_kept() {
    let command = claude::list_command(base(), Path::new("/private/tmp"));
    assert_eq!(
        arguments(&command),
        [
            "-p",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--verbose",
            "--strict-mcp-config",
            "--mcp-config",
            r#"{"mcpServers":{}}"#,
            "--setting-sources=",
            "--settings",
            r#"{"disableAllHooks":true,"autoMemoryEnabled":false}"#,
            "--tools",
            "",
            "--permission-mode",
            "dontAsk",
            "--no-session-persistence",
        ]
    );
    assert_eq!(
        environment(&command),
        ["CLAUDE_CODE_DISABLE_AUTO_MEMORY", "PATH"]
    );
}

#[test]
fn codex_is_asked_through_its_app_server_with_the_login_overrides_of_a_run() {
    let command = codex::list_command(base());
    assert_eq!(
        arguments(&command),
        [
            "app-server",
            "-c",
            "forced_login_method=chatgpt",
            "-c",
            "cli_auth_credentials_store=auto",
        ]
    );
    assert_eq!(environment(&command), ["PATH"]);
}

/// With the tools installed on this Mac: says only how many models each gave.
#[tokio::test]
#[ignore = "runs the installed claude and codex; run by hand with --ignored"]
async fn the_installed_tools_give_their_lists() {
    let found = Shelves::default()
        .read(
            &Claude::default(),
            &Codex::default(),
            &CancellationToken::new(),
        )
        .await;
    println!(
        "claude: {} models, codex: {} models",
        found.claude.len(),
        found.codex.len()
    );
    assert!(!found.claude.is_empty() || !found.codex.is_empty());
}
