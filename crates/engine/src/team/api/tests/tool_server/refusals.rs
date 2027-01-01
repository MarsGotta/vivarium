//! Who the server answers, and what it refuses to read or write.

use super::*;

/// The status of a request sent as it comes, without the SDK: what a refusal is seen as.
fn post(
    port: u16,
    authorization: Option<&str>,
    origin: Option<&str>,
) -> Result<u16, Box<dyn Error>> {
    let body = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;
    let mut stream = TcpStream::connect(("127.0.0.1", port))?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut sent = format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    if let Some(value) = authorization {
        sent.push_str(&format!("Authorization: {value}\r\n"));
    }
    if let Some(value) = origin {
        sent.push_str(&format!("Origin: {value}\r\n"));
    }
    sent.push_str("\r\n");
    sent.push_str(body);
    stream.write_all(sent.as_bytes())?;
    let mut status = String::new();
    BufReader::new(stream).read_line(&mut status)?;
    Ok(status
        .split_whitespace()
        .nth(1)
        .ok_or("no status")?
        .parse()?)
}

/// Waits until nothing accepts a connection on `port` any more.
pub(super) fn refused(port: u16) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if TcpStream::connect(("127.0.0.1", port)).is_err() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

#[tokio::test]
async fn only_the_token_of_this_run_is_answered_and_the_listener_stops() -> Test {
    let run = opened()?;
    let config = run.config()?;
    let port = config.address.port();
    assert_eq!(config.address.ip(), Ipv4Addr::LOCALHOST);
    check_http_refusals(&config)?;
    let client = connect(&config).await?;
    assert_eq!(client.peer().list_tools(None).await?.tools.len(), 6);
    check_no_credential(run.space.path(), &config.token)?;
    run.engine.shutdown();
    assert!(refused(port), "the listener stopped when the engine closed");
    Ok(())
}

fn check_http_refusals(config: &Config) -> Test {
    let port = config.address.port();
    assert_eq!(post(port, None, None)?, 401);
    let mut wrong = config.token.clone();
    let last = wrong.pop().ok_or("empty token")?;
    wrong.push(if last == 'a' { 'b' } else { 'a' });
    assert_eq!(wrong.len(), config.token.len());
    assert_eq!(post(port, Some(&format!("Bearer {wrong}")), None)?, 401);
    assert_eq!(
        post(
            port,
            Some(&format!("Bearer {}", config.token)),
            Some("https://evil.example")
        )?,
        403,
        "a request from another origin is refused"
    );
    Ok(())
}

fn check_no_credential(space: &Path, token: &str) -> Test {
    for (_, bytes) in files(space)? {
        assert!(
            !bytes
                .windows(token.len())
                .any(|part| part == token.as_bytes())
        );
    }
    Ok(())
}

#[tokio::test]
async fn a_quote_that_is_not_there_a_branch_outside_the_work_and_a_dot_dot_path_are_refused() -> Test
{
    let run = started()?;
    run.open_work()?;
    let before = files(run.space.path())?;
    let client = run.client().await?;
    let proposals = [
        json!({ "branch": PART_2, "quote": "Una frase que no está en la parte", "label": "oficio", "rationale": RATIONALE }),
        json!({ "branch": "../../../etc/passwd", "quote": "root", "label": "oficio", "rationale": RATIONALE }),
        json!({ "branch": "branches/../index.md", "quote": "Tidewater", "label": "oficio", "rationale": RATIONALE }),
    ];
    for proposal in proposals {
        let answer = call(&client, "propose_comment", proposal.clone()).await?;
        assert_eq!(
            answer.is_error,
            Some(true),
            "{proposal} was kept: {}",
            text(&answer)
        );
        assert!(
            !text(&answer).is_empty(),
            "the refusal says nothing an agent can read"
        );
    }
    assert_eq!(
        files(run.space.path())?,
        before,
        "a refused proposal wrote something"
    );
    Ok(())
}

#[tokio::test]
async fn tools_4_a_leaves_link_cannot_send_a_proposal_outside_the_work() -> Test {
    let run = opened()?;
    let outside = tempfile::tempdir()?;
    let metadata = run.space.path().join(WORK).join(".vivarium");
    fs::create_dir(&metadata)?;
    symlink(outside.path(), metadata.join("leaves"))?;
    let client = run.client().await?;
    let result = call(
        &client,
        "propose_comment",
        json!({ "branch": PART_2, "quote": QUOTE, "label": "oficio", "rationale": RATIONALE }),
    )
    .await?;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("symbolic link"));
    assert_eq!(fs::read_dir(outside.path())?.count(), 0);
    Ok(())
}

#[tokio::test]
async fn without_a_committed_work_nothing_listens() -> Test {
    let run = started()?;
    let untouched = files(run.space.path())?;
    assert!(run.config().is_err(), "the library starts no server");

    run.engine.open_work(WORK)?;
    assert!(
        run.config().is_err(),
        "preparing the workspace starts no server"
    );
    run.engine.close_work();
    run.engine.serve_work(WORK);
    assert!(
        run.config().is_err(),
        "an abandoned open cannot start a server"
    );

    run.open_work()?;
    let port = run.config()?.address.port();
    run.engine.close_work();
    assert!(refused(port), "the listener stopped with the closed work");
    assert_eq!(files(run.space.path())?, untouched);
    Ok(())
}

#[tokio::test]
async fn tools_4_the_running_server_refuses_a_work_replaced_with_a_sibling() -> Test {
    let run = opened()?;
    let client = run.client().await?;
    let root = run.space.path();
    let original = root.join(WORK);
    let sibling = root.join("sibling");
    fs::rename(&original, &sibling)?;
    symlink(&sibling, &original)?;
    for (name, args) in [
        ("list_branches", json!({})),
        ("read_branch", json!({ "branch": PART_2 })),
        ("read_where_we_are", json!({})),
        (
            "propose_comment",
            json!({ "branch": PART_2, "quote": QUOTE, "label": "oficio", "rationale": RATIONALE }),
        ),
    ] {
        assert_eq!(
            call(&client, name, args).await?.is_error,
            Some(true),
            "{name}"
        );
    }
    assert!(!sibling.join(".vivarium").exists());

    Ok(())
}

#[tokio::test]
async fn tools_4_the_running_server_refuses_a_replacement_directory_at_the_same_path() -> Test {
    let run = opened()?;
    let client = run.client().await?;
    let root = run.space.path();
    let original = root.join(WORK);
    let sibling = root.join("sibling");
    fs::rename(&original, &sibling)?;
    fs::create_dir(&original)?;
    fs::write(
        original.join("index.md"),
        fs::read(sibling.join("index.md"))?,
    )?;
    assert_eq!(
        call(&client, "list_branches", json!({})).await?.is_error,
        Some(true)
    );
    Ok(())
}
