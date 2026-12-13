use super::*;

// review-3
#[test]
fn review_argv_is_the_read_only_contract_with_inline_mcp() {
    let directory = std::path::Path::new("/private/tmp/review-fixture");
    let command = review_command(
        process::command("/fixture/bin/claude", std::ffi::OsStr::new("/fixture/bin")),
        directory,
        SocketAddr::from(([127, 0, 0, 1], 32123)),
        "fixture-token",
        "review prompt",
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
        "--",
        "review prompt",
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
        "review",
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
        "review",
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
    let stage = observe(run(format!("'{limit}'")), &stop, |_| {}, false, &limited.0).await;
    assert_eq!(stage, ReviewStage::UsageLimit);
    let stage = observe(run(String::new()), &stop, |_| {}, false, &quiet.0).await;
    assert_ne!(stage, ReviewStage::UsageLimit);
    assert_eq!(limited.get(), Some(1_900_000_000));
    assert_eq!(quiet.get(), None);
}

/// The arguments of a launch with `tuning` flags before the prompt.
fn launched_with(tuning: &[&str]) -> Vec<String> {
    review_command_with(
        process::command("/fixture/bin/claude", std::ffi::OsStr::new("/fixture/bin")),
        std::path::Path::new("/private/tmp/review-fixture"),
        SocketAddr::from(([127, 0, 0, 1], 32123)),
        "fixture-token",
        "check prompt",
        tuning,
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

// The presence check runs on the fast model: haiku, sonnet when haiku is busy, and low effort.
#[test]
fn the_fast_launch_asks_for_haiku_with_sonnet_as_the_fallback_at_low_effort() {
    let (plain, fast) = (launched_with(&[]), launched_with(FAST));
    assert_eq!(flag(&fast, "--model").as_deref(), Some("haiku"));
    assert_eq!(flag(&fast, "--fallback-model").as_deref(), Some("sonnet"));
    assert_eq!(flag(&fast, "--effort").as_deref(), Some("low"));
    for name in ["--model", "--fallback-model", "--effort"] {
        assert_eq!(flag(&plain, name), None, "a review sets no {name}");
    }
}

// ...and nothing is taken away: the same arguments, plus the three flags, before the prompt.
#[test]
fn the_fast_launch_keeps_every_restriction_of_a_review() {
    let (plain, fast) = (launched_with(&[]), launched_with(FAST));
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
    assert_eq!(fast.last().map(String::as_str), Some("check prompt"));
}
