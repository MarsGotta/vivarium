//! The Claude Code and the Codex installed on this Mac, started as each kind of run starts them and asked
//! which of Vivarium's tools they reach. Neither asks a model anything, so it costs the author nothing.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Write};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

use crate::team::api::tests::tool_server::{PART_2, Test, started};
use crate::team::assistants;
use crate::team::tools::{self, Running};

/// The program `name` as the author's own shell finds it, or none.
fn installed(name: &str) -> Option<String> {
    let found = Command::new("/bin/zsh")
        .args(["-lic", &format!("command -v {name}")])
        .output()
        .ok()?;
    let path = String::from_utf8(found.stdout).ok()?.trim().to_owned();
    path.starts_with('/').then_some(path)
}

/// What an answer is to whoever asked: not the one waited for, one that says to ask again, or the one.
enum Heard {
    Other,
    NotYet,
    Answer,
}

/// Says `lines` to the program and gives the answer it ends up with, asking the last line again while it
/// says that it is not ready.
fn asked(
    mut command: Command,
    lines: &[Value],
    judge: impl Fn(&Value) -> Heard,
) -> Result<Value, Box<dyn std::error::Error>> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut input = child.stdin.take().ok_or("no stdin")?;
    for line in lines {
        writeln!(input, "{line}")?;
    }
    let output = child.stdout.take().ok_or("no stdout")?;
    let (send, heard) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            let _ = send.send(serde_json::from_str::<Value>(&line).unwrap_or_default());
        }
    });
    let found = answer_of(&heard, (&mut input, lines), judge);
    drop(input);
    child.kill()?;
    child.wait()?;
    found
}

/// The first of what is heard that answers, asking the last line again while it says that it is not ready.
fn answer_of(
    heard: &mpsc::Receiver<Value>,
    (input, lines): (&mut ChildStdin, &[Value]),
    judge: impl Fn(&Value) -> Heard,
) -> Result<Value, Box<dyn std::error::Error>> {
    loop {
        let event = heard.recv_timeout(Duration::from_secs(30))?;
        match judge(&event) {
            Heard::Answer => return Ok(event),
            Heard::Other => {}
            Heard::NotYet => {
                thread::sleep(Duration::from_millis(200));
                writeln!(input, "{}", lines.last().ok_or("nothing to ask")?)?;
            }
        }
    }
}

fn claude_reaches(
    program: &str,
    server: &Running,
) -> Result<(String, BTreeSet<String>), Box<dyn std::error::Error>> {
    let folder = tempfile::tempdir()?;
    let mut launch = assistants::review_command(
        tokio::process::Command::new(program),
        folder.path(),
        server.address,
        &server.token,
    );
    launch.args(["--input-format", "stream-json"]);
    let said = asked(
        launch.into_std(),
        &[json!({ "type": "control_request", "request_id": "1",
            "request": { "subtype": "mcp_status" } })],
        |event| {
            let status = &event["response"]["response"]["mcpServers"][0]["status"];
            match event["type"].as_str() {
                Some("control_response") if status == "pending" => Heard::NotYet,
                Some("control_response") => Heard::Answer,
                _ => Heard::Other,
            }
        },
    )?;
    let one = &said["response"]["response"]["mcpServers"][0];
    let names = one["tools"].as_array().cloned().unwrap_or_default();
    let names = names
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .map(|name| name.trim_start_matches("mcp__vivarium__").to_owned())
        .collect();
    Ok((one["status"].to_string(), names))
}

fn codex_reaches(
    program: &str,
    server: &Running,
) -> Result<(String, BTreeSet<String>), Box<dyn std::error::Error>> {
    // A home of its own: the author's configuration and session are not read.
    let home = tempfile::tempdir()?;
    let mut launch = Command::new(program);
    launch
        .current_dir(home.path())
        .env("CODEX_HOME", home.path())
        .env(assistants::TOKEN, &*server.token)
        .args([
            "app-server",
            "-c",
            &assistants::vivarium_server(server.address),
        ]);
    let said = asked(
        launch,
        &[
            json!({ "id": 1, "method": "initialize",
                "params": { "clientInfo": { "name": "vivarium", "version": "1" } } }),
            json!({ "method": "initialized" }),
            json!({ "id": 2, "method": "mcpServerStatus/list", "params": {} }),
        ],
        |event| {
            if event["id"] == 2 {
                Heard::Answer
            } else {
                Heard::Other
            }
        },
    )?;
    let servers = said["result"]["data"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let one = servers
        .iter()
        .find(|one| one["name"] == "vivarium")
        .cloned()
        .unwrap_or_default();
    let names = one["tools"]
        .as_object()
        .map(|tools| tools.keys().cloned().collect())
        .unwrap_or_default();
    Ok((said["error"].to_string(), names))
}

#[test]
#[ignore = "starts the installed claude and codex, which ask no model; run by hand with --ignored"]
fn the_installed_tools_reach_the_tools_of_every_run() -> Test {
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
    let mut wrong = Vec::new();
    for (name, vivarium) in tools::every_run(made).ok_or("a run has no server")? {
        let offered: BTreeSet<String> = vivarium
            .offered()
            .into_iter()
            .map(|(tool, _)| tool)
            .collect();
        let server = tools::start(vivarium).ok_or("no server")?;
        for (tool, reaches) in [
            (
                "claude",
                claude_reaches as fn(&str, &Running) -> Result<_, _>,
            ),
            ("codex", codex_reaches),
        ] {
            let Some(program) = installed(tool) else {
                println!("{tool} is not installed");
                continue;
            };
            let (status, found) = reaches(&program, &server)?;
            println!("{name} · {tool}: {} of {}", found.len(), offered.len());
            if found != offered {
                wrong.push(format!("{name} · {tool}: {status} {found:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}
