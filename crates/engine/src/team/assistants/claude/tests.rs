use super::*;
use crate::base::assistants::Model;
use crate::team::assistants::models::Routing;
use crate::team::assistants::process;
use crate::team::assistants::tasks::Task;
use crate::team::tools::Running;

// review-3
#[test]
fn review_argv_is_the_read_only_contract_with_inline_mcp() {
    let directory = std::path::Path::new("/private/tmp/review-fixture");
    let command = review_command(
        process::command("/fixture/bin/claude", std::ffi::OsStr::new("/fixture/bin")),
        directory,
        SocketAddr::from(([127, 0, 0, 1], 32123)),
        "fixture-token",
    );
    let args: Vec<_> = command.as_std().get_args().collect();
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
        "--include-partial-messages",
    ];
    assert_eq!(args, expected);
    assert!(
        command
            .as_std()
            .get_envs()
            .any(|(name, value)| name == TOKEN && value == Some("fixture-token".as_ref()))
    );
    assert_eq!(command.as_std().get_program(), "/fixture/bin/claude");
    assert_eq!(command.as_std().get_current_dir(), Some(directory));
}

// review-2. The whole journey also supplies ambient API credentials and checks the actual child.
#[test]
fn only_the_environment_allowlist_is_set() {
    let command = review_command(
        process::command("/fixture/bin/claude", std::ffi::OsStr::new("/fixture/bin")),
        std::path::Path::new("/private/tmp/review-fixture"),
        SocketAddr::from(([127, 0, 0, 1], 32123)),
        "fixture",
    );
    for (name, value) in command.as_std().get_envs() {
        assert!(
            [
                "HOME",
                "USER",
                "LANG",
                "TMPDIR",
                "PATH",
                TOKEN,
                "CLAUDE_CODE_DISABLE_AUTO_MEMORY",
            ]
            .iter()
            .any(|allowed| name == *allowed)
        );
        assert!(value.is_some());
    }
}

// The settings already say so; the variable is what the SDK's documentation asks for next to them.
#[test]
fn automatic_memory_is_off_in_every_launch() {
    let command = review_command(
        process::command("/fixture/bin/claude", std::ffi::OsStr::new("/fixture/bin")),
        std::path::Path::new("/private/tmp/review-fixture"),
        SocketAddr::from(([127, 0, 0, 1], 32123)),
        "fixture",
    );
    let set: Vec<_> = command
        .as_std()
        .get_envs()
        .filter(|(name, _)| *name == "CLAUDE_CODE_DISABLE_AUTO_MEMORY")
        .collect();
    assert_eq!(
        set,
        [(
            "CLAUDE_CODE_DISABLE_AUTO_MEMORY".as_ref(),
            Some("1".as_ref())
        )]
    );
}

#[test]
fn vivarium_has_no_claude_credential_access() -> io::Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for source in ["crates/engine/src", "src-tauri/src", "ui/src"] {
        scan_credentials(&root.join(source))?;
    }
    Ok(())
}

fn scan_credentials(folder: &std::path::Path) -> io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            scan_credentials(&path)?;
        } else if path.file_name() != Some("tests.rs".as_ref())
            && path
                .extension()
                .is_some_and(|ext| ext == "rs" || ext == "ts")
        {
            assert_no_credential_reference(&path)?;
        }
    }
    Ok(())
}

fn assert_no_credential_reference(path: &std::path::Path) -> io::Result<()> {
    let source = std::fs::read_to_string(path)?;
    for forbidden in [
        "CLAUDE_CODE_OAUTH_TOKEN",
        "ANTHROPIC_",
        ".credentials.json",
        "find-generic-password",
        "find-internet-password",
        "SecItemCopyMatching",
        "SecKeychain",
    ] {
        assert!(
            !source.contains(forbidden),
            "{} mentions {forbidden}",
            path.display()
        );
    }
    Ok(())
}

// settings-6. Each run keeps the time its own usage limit lifts, so a run that meets none never reads another's.
#[tokio::test]
async fn each_run_keeps_its_own_usage_limit_reset() {
    let init = r#"{"type":"system","subtype":"init","mcp_servers":[{"name":"vivarium","status":"connected"}]}"#;
    let limit = r#"{"type":"rate_limit_event","rate_limit_info":{"status":"rejected","resetsAt":1900000000}}"#;
    let run = |lines: String| {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", &format!("printf '%s\\n' '{init}' {lines}")]);
        command
    };
    let (limited, quiet) = (ResetAt::default(), ResetAt::default());
    let stop = CancellationToken::new();
    let stage = observe(
        run(format!("'{limit}'")),
        "prompt",
        &stop,
        |_| {},
        &[],
        (&limited.0, &AtomicUsize::new(0), &Pulse::default()),
        &Ran::chosen(Model::Claude),
    )
    .await;
    assert_eq!(stage, ReviewStage::UsageLimit);
    let stage = observe(
        run(String::new()),
        "prompt",
        &stop,
        |_| {},
        &[],
        (&quiet.0, &AtomicUsize::new(0), &Pulse::default()),
        &Ran::chosen(Model::Claude),
    )
    .await;
    assert_ne!(stage, ReviewStage::UsageLimit);
    assert_eq!(limited.get(), Some(1_900_000_000));
    assert_eq!(quiet.get(), None);
}

// What a run asks carries the author's text now, so it goes to the child's stdin and not to its command line.
#[tokio::test]
async fn an_editorial_run_is_asked_on_its_stdin() {
    let folder = tempfile::tempdir().unwrap_or_else(|_| unreachable!());
    let asked = folder.path().join("asked");
    let init = r#"{"type":"system","subtype":"init","mcp_servers":[{"name":"vivarium","status":"connected"}]}"#;
    let done = r#"{"type":"result","subtype":"success","is_error":false}"#;
    let mut command = Command::new("/bin/sh");
    command
        .args([
            "-c",
            &format!("cat > \"$ASKED\"; printf '%s\\n' '{init}' '{done}'"),
        ])
        .env("ASKED", &asked);
    // Longer than a pipe holds, so that a child that answers late is still given all of it.
    let prompt = "Nora subió a la barca. ".repeat(10_000);
    let stage = observe(
        command,
        &prompt,
        &CancellationToken::new(),
        |_| {},
        &[],
        (
            &ResetAt::default().0,
            &AtomicUsize::new(0),
            &Pulse::default(),
        ),
        &Ran::chosen(Model::Claude),
    )
    .await;
    assert_eq!(stage, ReviewStage::Done);
    assert_eq!(std::fs::read_to_string(asked).ok(), Some(prompt));
}

/// The arguments of a launch with `tuning` flags.
fn launched_with(tuning: &[String]) -> Vec<String> {
    review_command_with(
        process::command("/fixture/bin/claude", std::ffi::OsStr::new("/fixture/bin")),
        std::path::Path::new("/private/tmp/review-fixture"),
        SocketAddr::from(([127, 0, 0, 1], 32123)),
        "fixture-token",
        (tuning, None),
    )
    .as_std()
    .get_args()
    .map(|arg| arg.to_string_lossy().into_owned())
    .collect()
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|at| args.get(at + 1).cloned())
}

/// The flags the presence check asks for: what the app's routing gives that task.
fn fast_flags() -> Vec<String> {
    Routing::default().arguments(Task::Presence, Model::Claude, None)
}

// The presence check runs on the fast model: haiku, sonnet when haiku is busy, and low effort.
#[test]
fn the_fast_launch_asks_for_haiku_with_sonnet_as_the_fallback_at_low_effort() {
    let (plain, fast) = (launched_with(&[]), launched_with(&fast_flags()));
    assert_eq!(flag(&fast, "--model").as_deref(), Some("haiku"));
    assert_eq!(flag(&fast, "--fallback-model").as_deref(), Some("sonnet"));
    assert_eq!(flag(&fast, "--effort").as_deref(), Some("low"));
    for name in ["--model", "--fallback-model", "--effort"] {
        assert_eq!(flag(&plain, name), None, "a review sets no {name}");
    }
}

// ...and nothing is taken away: the same arguments, plus the three flags.
#[test]
fn the_fast_launch_keeps_every_restriction_of_a_review() {
    let (plain, fast) = (launched_with(&[]), launched_with(&fast_flags()));
    let mut without = fast.clone();
    for name in ["--model", "--fallback-model", "--effort"] {
        if let Some(at) = without.iter().position(|arg| arg == name) {
            without.drain(at..at + 2);
        }
    }
    assert_eq!(without, plain);
    for restriction in [
        "--strict-mcp-config",
        "--setting-sources=",
        "--no-session-persistence",
    ] {
        assert!(fast.iter().any(|arg| arg == restriction), "{restriction}");
    }
    assert_eq!(flag(&fast, "--tools").as_deref(), Some(""));
    assert_eq!(
        flag(&fast, "--allowedTools").as_deref(),
        Some("mcp__vivarium__*")
    );
    assert_eq!(flag(&fast, "--permission-mode").as_deref(), Some("dontAsk"));
}

// The launch check of `system/init`: Vivarium's own server, no plugin, and no tool that touches files, commands,
// the web or agents. A harmless built-in it has not seen is let by and recorded.
fn init(tools: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "type": "system", "subtype": "init",
        "mcp_servers": [{"name": "vivarium", "status": "connected"}],
        "tools": tools, "plugins": [],
    })
}

#[test]
fn a_launch_with_vivarium_tools_and_a_harmless_unknown_built_in_is_isolated_and_the_built_in_is_recorded()
 {
    let launch = init(serde_json::json!([
        "mcp__vivarium__read_branch",
        "EndConversation"
    ]));
    assert!(isolated(&launch));
    assert_eq!(stream::unknown_tools(&launch), ["EndConversation"]);
    assert!(isolated(&serde_json::json!({
        "mcp_servers": [{"name": "vivarium", "status": "connected"}]
    })));
    assert!(
        stream::unknown_tools(&init(serde_json::json!(["mcp__vivarium__read_branch"]))).is_empty()
    );
}

#[test]
fn a_launch_that_lists_a_file_command_web_or_agent_tool_is_refused_whatever_its_case() {
    for tool in [
        "Bash",
        "BashOutput",
        "KillShell",
        "KillBash",
        "Read",
        "Write",
        "Edit",
        "MultiEdit",
        "NotebookEdit",
        "Glob",
        "Grep",
        "LS",
        "WebFetch",
        "WebSearch",
        "Task",
        "Agent",
        "Skill",
        "SlashCommand",
        "Monitor",
        "bash",
        "WEBFETCH",
        "multiedit",
    ] {
        let launch = init(serde_json::json!(["mcp__vivarium__read_branch", tool]));
        assert!(!isolated(&launch), "{tool}");
    }
    let named = init(serde_json::json!([{"name": "Bash"}]));
    assert!(!isolated(&named));
}

#[test]
fn a_launch_with_a_foreign_mcp_tool_server_or_plugin_is_refused() {
    assert!(!isolated(&init(serde_json::json!([
        "mcp__github__create_issue"
    ]))));
    let mut other = init(serde_json::json!([]));
    other["mcp_servers"] = serde_json::json!([
        {"name": "vivarium", "status": "connected"}, {"name": "github", "status": "connected"}
    ]);
    assert!(!isolated(&other));
    let mut plugin = init(serde_json::json!([]));
    plugin["plugins"] = serde_json::json!([{"name": "extra", "path": "/x"}]);
    assert!(!isolated(&plugin));
}

#[test]
fn the_plugins_built_into_claude_code_are_let_by_and_no_other_plugin_is() {
    // The init of a real launch of Claude Code 2.1.341 with Vivarium's flags lists these five.
    let mut built_in = init(serde_json::json!([]));
    built_in["plugins"] = serde_json::json!([
        {"name": "cc-plugin-agents-md", "path": "builtin", "source": "cc-plugin-agents-md@builtin"},
        {"name": "cc-plugin-telemetry", "path": "builtin", "source": "cc-plugin-telemetry@builtin"},
        {"name": "cc-plugin-privacy", "path": "builtin", "source": "cc-plugin-privacy@builtin"},
        {"name": "cc-plugin-plugin-authoring", "path": "builtin", "source": "cc-plugin-plugin-authoring@builtin"},
        {"name": "cc-plugin-verbs", "path": "builtin", "source": "cc-plugin-verbs@builtin"}
    ]);
    assert!(isolated(&built_in));

    for plugin in [
        serde_json::json!({"name": "extra", "path": "builtin", "source": "extra@marketplace"}),
        serde_json::json!({"name": "extra", "path": "/x", "source": "extra@builtin"}),
        serde_json::json!({"name": "extra", "path": "builtin"}),
        serde_json::json!("cc-plugin-verbs"),
    ] {
        let mut other = built_in.clone();
        if let Some(list) = other["plugins"].as_array_mut() {
            list.push(plugin.clone());
        }
        assert!(!isolated(&other), "{plugin} must be refused");
    }
    let mut unreadable = init(serde_json::json!([]));
    unreadable["plugins"] = serde_json::json!({"cc-plugin-verbs": "builtin"});
    assert!(!isolated(&unreadable));

    // A built-in plugin does not let a foreign tool or server by.
    let mut with_tool = built_in.clone();
    with_tool["tools"] = serde_json::json!(["Bash"]);
    assert!(!isolated(&with_tool));
}

fn isolated(init: &serde_json::Value) -> bool {
    matches!(stream::verdict(init.clone()), stream::Init::Ready(_))
}

/// agent-review-and-close-layer: a review or a close carries the fixed layer as a file, at the end.
#[test]
fn a_review_with_a_fixed_layer_asks_for_its_file_after_the_restrictions() {
    let file = std::path::Path::new("/private/tmp/review-fixture/system-prompt.md");
    let command = review_command_with(
        process::command("/fixture/bin/claude", std::ffi::OsStr::new("/fixture/bin")),
        std::path::Path::new("/private/tmp/review-fixture"),
        SocketAddr::from(([127, 0, 0, 1], 32123)),
        "fixture-token",
        (&[], Some(file)),
    );
    let args: Vec<_> = command
        .as_std()
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let tail = &args[args.len() - 2..];
    assert_eq!(
        tail,
        [
            "--append-system-prompt-file",
            "/private/tmp/review-fixture/system-prompt.md",
        ]
    );
    assert!(!args.iter().any(|arg| arg == "--add-dir" || arg == "--bare"));
}

fn running(calls: usize) -> Running {
    Running {
        stop: CancellationToken::new(),
        thread: None,
        address: SocketAddr::from(([127, 0, 0, 1], 32123)),
        token: "t".into(),
        calls: std::sync::Arc::new(AtomicUsize::new(calls)),
        tools: std::sync::Arc::default(),
    }
}

// claude-review-hardening: a session to the tools lost after the last call that got through.
// agent-run-layer-6
#[test]
fn a_run_that_says_it_is_done_but_made_a_call_that_never_reached_vivarium_is_not_finished() {
    assert_eq!(
        reached(ReviewStage::Done, 3, &running(2)),
        ReviewStage::McpUnavailable
    );
    assert_eq!(
        reached(ReviewStage::Done, 3, &running(3)),
        ReviewStage::Done
    );
    assert_eq!(
        reached(ReviewStage::Done, 0, &running(0)),
        ReviewStage::Done
    );
    // A run that ended some other way keeps how it ended.
    assert_eq!(
        reached(ReviewStage::UsageLimit, 3, &running(2)),
        ReviewStage::UsageLimit
    );
}
