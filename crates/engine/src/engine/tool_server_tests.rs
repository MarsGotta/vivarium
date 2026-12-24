//! The MCP server the agents reach Vivarium through, driven by the SDK's own client over Streamable
//! HTTP against a real author space in a temporary folder: what it answers, what it writes, and what
//! it refuses.

use std::error::Error;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use super::{Engine, EngineEvent, lock};
use crate::comments::Comment;
use rmcp::model::{CallToolRequestParams, CallToolResult, ContentBlock, Tool};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use rmcp::{RoleClient, ServiceExt, service::RunningService};
use serde_json::{Value, json};

pub(super) type Test = Result<(), Box<dyn Error>>;
pub(super) type Client = RunningService<RoleClient, ()>;
pub(super) type FileSnapshot = Vec<(PathBuf, Vec<u8>)>;

pub(super) const WORK: &str = "tidewater";
pub(super) const EPISODE: &str = "branches/ep3-harvest-festival/branch.md";
pub(super) const CHAPTER: &str = "branches/ep3-harvest-festival/ch-05-iris/branch.md";
pub(super) const PART_1: &str = "branches/ep3-harvest-festival/ch-05-iris/part-1.md";
pub(super) const PART_2: &str = "branches/ep3-harvest-festival/ch-05-iris/part-2.md";
const LEAVES: &str =
    "tidewater/.vivarium/leaves/branches/ep3-harvest-festival/ch-05-iris/part-2.md.json";
const WHERE_WE_ARE: &str = "\nLa marea sube y el faro sigue apagado.\n";
const QUOTE: &str = "Cuando la campana dio las diez";
const RATIONALE: &str = "En la parte (I) solo Nora conoce la señal.";
const PROPOSAL: &str = "Cuando sonó la campana";
const ROOT: &str = "roots/objects/campana.md";
const PROSE_2: &str = "\nEl muelle olía a sal y a gasóleo frío de la noche. Iris caminaba delante, con las manos hundidas en el chaquetón.\n\nCuando la campana dio las diez, Iris se volvió por fin. Tenía la cara de quien ha decidido algo.\n\n—No hace falta que te quedes —dijo Nora.\n\n—Me quedo.\n\nDurante un rato solo se oyó el agua contra los pilotes. En el bar del puerto alguien silbaba una canción.\n\nNora se tocó el bolsillo del abrigo; allí seguía el fajo de cartas.\n\n—¿Piensas quedarte callada hasta que salga el ferry?\n\nEl faro seguía apagado.\n";
const QUOTES: [&str; 8] = [
    "El muelle olía a sal",
    "Cuando la campana dio las diez",
    "No hace falta que te quedes",
    "Me quedo.",
    "solo se oyó el agua contra los pilotes",
    "allí seguía el fajo de cartas",
    "hasta que salga el ferry",
    "El faro seguía apagado.",
];

// ── A space, an engine and the run's file ────────────────────────────────────────────────────────

/// An author space with the work "Tidewater": an episode, a chapter, a published part and a draft.
pub(super) fn space() -> Result<tempfile::TempDir, Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let work = dir.path().join(WORK);
    let chapter = work.join("branches/ep3-harvest-festival/ch-05-iris");
    fs::create_dir_all(&chapter)?;
    fs::write(
        dir.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    fs::write(
        work.join("index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\n---\n",
    )?;
    fs::write(
        work.join("where-we-are.md"),
        format!("---\ntype: State\n---\n{WHERE_WE_ARE}"),
    )?;
    fs::write(work.join(EPISODE), branch("episode", 3, "stable"))?;
    fs::write(chapter.join("branch.md"), branch("chapter", 5, "draft"))?;
    fs::write(
        chapter.join("part-1.md"),
        part(1, "stable", "\nLa parte publicada.\n"),
    )?;
    fs::write(chapter.join("part-2.md"), part(2, "draft", PROSE_2))?;
    Ok(dir)
}

fn branch(level: &str, order: u32, status: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: {level}\nstatus: {status}\nx-vivarium-order: {order}\n---\n\nGuía de la rama.\n"
    )
}

fn part(order: u32, status: &str, prose: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: part\nstatus: {status}\nx-vivarium-order: {order}\n---{prose}"
    )
}

/// An engine on a fresh space, with the channel its events come through.
pub(crate) struct Run {
    pub(super) engine: Engine,
    pub(super) space: tempfile::TempDir,
    pub(super) events: Receiver<EngineEvent>,
}

impl Run {
    /// The tools of the open work, as a chat is given them.
    pub(crate) fn tools(&self) -> Option<crate::ai::Vivarium> {
        lock(&self.engine.server).vivarium.clone()
    }

    pub(super) async fn client(&self) -> Result<Client, Box<dyn Error>> {
        connect(&self.config()?).await
    }
}

pub(crate) fn started() -> Result<Run, Box<dyn Error>> {
    let space = space()?;
    let (events, inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
    engine.open_space(space.path());
    Ok(Run {
        space,
        engine,
        events: inbox,
    })
}

pub(crate) fn opened() -> Result<Run, Box<dyn Error>> {
    let run = started()?;
    run.open_work()?;
    Ok(run)
}

/// The bound address and the credential delivered to the MCP client in memory.
pub(super) struct Config {
    pub(super) url: String,
    pub(super) address: SocketAddr,
    pub(super) token: String,
}

impl Run {
    fn config(&self) -> Result<Config, Box<dyn Error>> {
        let server = lock(&self.engine.server);
        let running = server.test_server.as_ref().ok_or("no serving work")?;
        Ok(Config {
            url: format!("http://{}/mcp", running.address),
            address: running.address,
            token: running.token.to_string(),
        })
    }

    pub(super) fn open_work(&self) -> Test {
        self.engine.open_work(WORK)?;
        self.engine.serve_work(WORK);
        let mut server = lock(&self.engine.server);
        server.test_server = server.vivarium.clone().and_then(crate::ai::start);
        Ok(())
    }
}

// ── Talking to the server ────────────────────────────────────────────────────────────────────────

pub(super) async fn connect(config: &Config) -> Result<Client, Box<dyn Error>> {
    let mut settings = StreamableHttpClientTransportConfig::with_uri(config.url.clone());
    settings.auth_header = Some(config.token.clone());
    Ok(
        ().serve(StreamableHttpClientTransport::from_config(settings))
            .await?,
    )
}

fn request(name: &str, arguments: Value) -> Result<CallToolRequestParams, Box<dyn Error>> {
    let mut params = CallToolRequestParams::new(name.to_owned());
    params.arguments = Some(serde_json::from_value(arguments)?);
    Ok(params)
}

pub(super) async fn call(
    client: &Client,
    name: &str,
    arguments: Value,
) -> Result<CallToolResult, Box<dyn Error>> {
    Ok(client.peer().call_tool(request(name, arguments)?).await?)
}

/// The text a tool answered with.
pub(super) fn text(result: &CallToolResult) -> String {
    result
        .content
        .iter()
        .filter_map(|block| match block {
            ContentBlock::Text(text) => Some(text.text.clone()),
            _ => None,
        })
        .collect()
}

pub(super) fn names(tools: &[Tool]) -> Vec<String> {
    tools.iter().map(|tool| tool.name.to_string()).collect()
}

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

// ── What the tests compare with ───────────────────────────────────────────────────────────────────

/// The prose of a branch file: every byte after the line that closes its front matter.
pub(super) fn prose_of(file: &str) -> &str {
    let opened = file.strip_prefix("---\n").unwrap_or(file);
    opened
        .find("\n---\n")
        .map_or(opened, |at| &opened[at + "\n---\n".len()..])
}

/// Every file under `dir` with its bytes, in path order.
pub(super) fn files(dir: &Path) -> Result<FileSnapshot, Box<dyn Error>> {
    let mut out = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in fs::read_dir(&folder)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                out.push((path.clone(), fs::read(&path)?));
            }
        }
    }
    out.sort();
    Ok(out)
}

fn branch_ids(listed: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let value: Value = serde_json::from_str(listed)?;
    let ids = value["branches"]
        .as_array()
        .ok_or("no branches")?
        .iter()
        .filter_map(|branch| branch["id"].as_str().map(str::to_owned))
        .collect();
    Ok(ids)
}

fn comments(space: &Path) -> Result<Vec<Comment>, Box<dyn Error>> {
    let leaves: Value = serde_json::from_str(&fs::read_to_string(space.join(LEAVES))?)?;
    Ok(serde_json::from_value(leaves["comments"].clone())?)
}

/// Waits until nothing accepts a connection on `port` any more.
fn refused(port: u16) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if TcpStream::connect(("127.0.0.1", port)).is_err() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

// ── tools-1 ───────────────────────────────────────────────────────────────────────────────────────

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

// ── tools-2 ───────────────────────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn the_read_tools_answer_with_the_files_as_they_are_saved() -> Test {
    let run = opened()?;
    let before = files(run.space.path())?;
    let client = run.client().await?;

    let listed = text(&call(&client, "list_branches", json!({})).await?);
    check_listing(&listed)?;
    let work = run.space.path().join(WORK);
    let prose = text(&call(&client, "read_branch", json!({ "branch": PART_2 })).await?);
    assert_eq!(
        prose,
        prose_of(&fs::read_to_string(work.join(PART_2))?),
        "the prose of part 2 as saved"
    );
    let where_we_are = text(&call(&client, "read_where_we_are", json!({})).await?);
    assert_eq!(where_we_are, WHERE_WE_ARE, "«Dónde estamos» as saved");
    assert_eq!(
        files(run.space.path())?,
        before,
        "reading changed a file of the space"
    );
    Ok(())
}

fn check_listing(listed: &str) -> Test {
    assert_eq!(
        branch_ids(listed)?,
        [EPISODE, CHAPTER, PART_1, PART_2],
        "every branch of the work, in tree order"
    );
    let branches: Value = serde_json::from_str(listed)?;
    assert_eq!(
        branches["branches"][0]["status"],
        Value::Null,
        "the episode only holds a plan: it is no draft and no published part"
    );
    assert_eq!(branches["branches"][0]["role"], "plan");
    assert_eq!(branches["branches"][2]["role"], "text");
    assert_eq!(
        branches["branches"][1]["status"], "draft",
        "the chapter keeps its own saved status"
    );
    assert_eq!(
        branches["branches"][2]["status"], "stable",
        "part 1 is published"
    );
    let part_2 = &branches["branches"][3];
    assert_eq!(part_2["level"], "part", "part 2 is a part");
    assert_eq!(
        part_2["status"], "draft",
        "part 2 is a draft, as its file records"
    );

    Ok(())
}

// ── tools-3 ───────────────────────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn a_comment_on_a_fragment_reaches_the_leaves_file_and_the_app() -> Test {
    let run = open_with_bell_root()?;
    let branch = run.engine.open_branch(WORK, PART_2)?;
    let before = files(run.space.path())?;
    let client = run.client().await?;

    let answer = call(
        &client,
        "propose_comment",
        json!({ "branch": PART_2, "quote": QUOTE, "label": "continuidad", "rationale": RATIONALE, "proposal": PROPOSAL, "root": ROOT }),
    )
    .await?;
    assert_eq!(
        answer.is_error,
        Some(false),
        "the proposal is kept: {}",
        text(&answer)
    );

    let path = run.space.path().join(LEAVES);
    check_comment(&path, &answer)?;
    check_event(&run)?;
    let cards = run.engine.branch_comments(WORK, PART_2, &branch.revision)?;
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].comment.quote, QUOTE);
    assert_eq!(
        cards[0].ranges.len(),
        1,
        "the review panel can highlight the quote"
    );
    let mut after = files(run.space.path())?;
    after.retain(|(file, _)| file != &path);
    assert_eq!(after, before, "only the branch's leaves file was added");
    Ok(())
}

fn open_with_bell_root() -> Result<Run, Box<dyn Error>> {
    let run = started()?;
    let root = run.space.path().join(WORK).join(ROOT);
    fs::create_dir_all(root.parent().ok_or("no root folder")?)?;
    fs::write(root, "---\ntype: Object\ntitle: La campana\n---\n")?;
    run.open_work()?;
    Ok(run)
}

fn check_comment(path: &Path, answer: &CallToolResult) -> Test {
    let leaves: Value = serde_json::from_slice(&fs::read(path)?)?;
    assert_eq!(leaves["version"], 1, "the file is version 1");
    let stored = &leaves["comments"][0];
    let returned: Value = serde_json::from_str(&text(answer))?;
    assert_eq!(returned, json!({ "id": stored["id"], "status": "open" }));
    assert_eq!(
        stored["author"], "ai",
        "the comment was proposed by an agent"
    );
    assert_eq!(stored["label"], "continuidad");
    assert_eq!(stored["root"], ROOT);
    assert_eq!(stored["quote"], QUOTE);
    assert_eq!(stored["rationale"], RATIONALE);
    assert_eq!(stored["proposal"], PROPOSAL);
    assert_eq!(stored["status"], "open");
    assert_eq!(stored["reason"], Value::Null);
    assert_eq!(stored["thread"], json!([]));
    assert_eq!(
        stored["createdAt"], "2026-12-09T12:00:00Z",
        "the moment the app's clock gave"
    );
    let prefix = stored["prefix"].as_str().ok_or("no prefix")?;
    let suffix = stored["suffix"].as_str().ok_or("no suffix")?;
    let anchored = format!("{prefix}{QUOTE}{suffix}");
    assert_eq!(
        PROSE_2.matches(&anchored).count(),
        1,
        "the quote with its context is in the prose once"
    );
    assert!(prefix.chars().count() <= 32);
    assert!(suffix.chars().count() <= 32);
    Ok(())
}

fn check_event(run: &Run) -> Test {
    let event = run.events.recv_timeout(Duration::from_secs(5))?;
    let EngineEvent::CommentCreated(created) = event else {
        return Err("the app was told something else".into());
    };
    assert_eq!(
        created.branch_id, PART_2,
        "the app is told which branch the comment is on"
    );
    assert_eq!(
        created.comment.quote, QUOTE,
        "the app is told what the comment says"
    );
    Ok(())
}

#[test]
fn tools_3_opening_a_work_recovers_an_interrupted_leaves_write() -> Test {
    let run = started()?;
    let file = run.space.path().join(LEAVES);
    let folder = file.parent().ok_or("no leaves folder")?;
    fs::create_dir_all(folder)?;
    let backup = folder.join(".part-2.md.json.vivarium-old-123-0");
    let saved = b"{\"version\":1,\"comments\":[]}\n";
    fs::write(&backup, saved)?;
    run.engine.open_work(WORK)?;
    assert_eq!(fs::read(file)?, saved);
    assert!(!backup.exists());
    Ok(())
}

// ── tools-4 ───────────────────────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn review_4_continuity_without_a_root_of_this_work_is_refused() -> Test {
    let run = opened()?;
    let before = files(run.space.path())?;
    let client = run.client().await?;
    let proposal = json!({
        "branch": PART_2, "quote": QUOTE, "label": "continuidad", "rationale": RATIONALE
    });
    let answer = call(&client, "propose_comment", proposal.clone()).await?;
    assert_eq!(answer.is_error, Some(true));
    for root in [ROOT, PART_2, "../other/roots/objects/campana.md"] {
        let mut proposal = proposal.clone();
        proposal["root"] = json!(root);
        let answer = call(&client, "propose_comment", proposal).await?;
        assert_eq!(answer.is_error, Some(true), "accepted {root}");
    }
    assert_eq!(files(run.space.path())?, before);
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

// ── tools-5 ───────────────────────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn the_tools_are_four_reads_and_one_comment() -> Test {
    let run = started()?;
    run.open_work()?;
    let client = run.client().await?;
    let tools = client.peer().list_tools(None).await?.tools;

    assert_eq!(
        names(&tools),
        [
            "list_branches",
            "read_branch",
            "read_where_we_are",
            "read_story_state",
            "propose_comment",
            "read_more"
        ],
        "the tools are the allowlist"
    );
    for tool in tools[..4].iter().chain(&tools[5..]) {
        let read_only = tool
            .annotations
            .as_ref()
            .and_then(|notes| notes.read_only_hint);
        assert_eq!(
            read_only,
            Some(true),
            "{} does not say it only reads",
            tool.name
        );
    }
    let proposal = &tools[4];
    let read_only = proposal
        .annotations
        .as_ref()
        .and_then(|notes| notes.read_only_hint);
    assert_ne!(read_only, Some(true), "propose_comment is not a read");
    Ok(())
}

// ── tools-6 ───────────────────────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn comments_proposed_at_once_for_one_branch_are_all_kept() -> Test {
    let run = started()?;
    git(run.space.path(), &["init", "-q"])?;
    assert!(run.engine.open_work(WORK)?.keeps_versions);
    run.open_work()?;
    let branch_file = run.space.path().join(WORK).join(PART_2);
    let before = fs::read(&branch_file)?;
    let client = run.client().await?;
    propose_concurrently(&client).await?;
    check_concurrent_comments(&run)?;
    assert_eq!(fs::read(branch_file)?, before);
    Ok(())
}

async fn propose_concurrently(client: &Client) -> Test {
    let mut proposals = tokio::task::JoinSet::new();
    for quote in QUOTES {
        let peer = client.peer().clone();
        let arguments =
            json!({ "branch": PART_2, "quote": quote, "label": "oficio", "rationale": RATIONALE });
        let request = request("propose_comment", arguments)?;
        proposals.spawn(async move { peer.call_tool(request).await });
    }
    while let Some(joined) = proposals.join_next().await {
        let answer = joined??;
        assert_eq!(
            answer.is_error,
            Some(false),
            "a proposal of the eight was refused: {}",
            text(&answer)
        );
    }

    Ok(())
}

fn check_concurrent_comments(run: &Run) -> Test {
    let space = run.space.path();
    let mut kept: Vec<String> = comments(space)?
        .into_iter()
        .map(|comment| comment.quote)
        .collect();
    kept.sort();
    let mut wanted: Vec<String> = QUOTES.iter().map(|quote| (*quote).to_owned()).collect();
    wanted.sort();
    assert_eq!(
        kept, wanted,
        "the leaves file of part 2 holds the eight comments"
    );
    run.engine.shutdown();
    assert_eq!(
        git(space, &["show", &format!("HEAD:{LEAVES}")])?,
        fs::read(space.join(LEAVES))?,
        "the shared store queues the appended leaves for the closing version"
    );
    Ok(())
}

fn git(space: &Path, args: &[&str]) -> Result<Vec<u8>, Box<dyn Error>> {
    let output = Command::new("git")
        .current_dir(space)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(args)
        .output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
    }
    Ok(output.stdout)
}

// ── tools-7 ───────────────────────────────────────────────────────────────────────────────────────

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

#[tokio::test]
async fn tools_3_markdown_and_rendered_quotes_have_the_same_editor_placement() -> Test {
    let run = opened()?;
    let source = "\nLa *campana* sonó antes del amanecer.\n";
    fs::write(
        run.space.path().join(WORK).join(PART_2),
        part(2, "draft", source),
    )?;
    let client = run.client().await?;
    for quote in ["La *campana* sonó", "La campana sonó"] {
        let result = call(
            &client,
            "propose_comment",
            json!({
                "branch": PART_2, "quote": quote, "label": "oficio", "rationale": RATIONALE
            }),
        )
        .await?;
        assert_eq!(result.is_error, Some(false), "{}", text(&result));
    }
    let branch = run.engine.open_branch(WORK, PART_2)?;
    let cards = run.engine.branch_comments(WORK, PART_2, &branch.revision)?;
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].comment.quote, "La campana sonó");
    assert_eq!(cards[0].ranges.len(), 1);
    assert_eq!(cards[0].ranges, cards[1].ranges);
    Ok(())
}

#[tokio::test]
async fn tools_3_a_saved_comment_detaches_before_the_editor_first_loads_it() -> Test {
    let run = opened()?;
    let branch = run.space.path().join(WORK).join(PART_2);
    let prefix = "La misma frase precede de nuevo ";
    let original = format!("{prefix}{QUOTE} y nadie dijo nada más.");
    let repeat = format!("{prefix}{QUOTE} y el viento lo borró todo.");
    fs::write(
        &branch,
        part(2, "draft", &format!("\n{original}\n\n{repeat}\n")),
    )?;
    let client = run.client().await?;
    let answer = call(
        &client,
        "propose_comment",
        json!({
            "branch": PART_2, "quote": QUOTE, "label": "oficio", "rationale": RATIONALE, "proposal": PROPOSAL
        }),
    )
    .await?;
    assert_eq!(answer.is_error, Some(false), "{}", text(&answer));

    fs::write(&branch, part(2, "draft", &format!("\n{repeat}\n")))?;
    let shown = run.engine.open_branch(WORK, PART_2)?;
    let cards = run.engine.branch_comments(WORK, PART_2, &shown.revision)?;
    assert_eq!(cards.len(), 1);
    assert!(
        cards[0].ranges.is_empty(),
        "the surviving repeat must not take over"
    );
    assert_eq!(cards[0].comment.quote, QUOTE);
    Ok(())
}

// ── the author's skills ───────────────────────────────────────────────────────────────────────────

fn put_skills(space: &Path) -> Test {
    let skill = space.join("skills/oficio");
    fs::create_dir_all(skill.join("references"))?;
    fs::create_dir_all(skill.join("scripts"))?;
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: oficio\ndescription: \"Úsala al escribir o revisar ficción.\"\n---\n\n# Oficio\n\nCada observación lleva su cita.\n",
    )?;
    fs::write(
        skill.join("references/reglas.md"),
        "Regla 8: cada observación con su cita.\n",
    )?;
    fs::write(skill.join("scripts/mantener.rb"), "puts 'no se ejecuta'\n")?;
    fs::write(space.join("secreto.md"), "fuera de la skill\n")?;
    symlink(space.join("secreto.md"), skill.join("references/fuera.md"))?;
    Ok(())
}

/// A review's server of the open work, as an agent connects to it.
async fn reviewing_client(run: &Run) -> Result<(Client, crate::ai::Running), Box<dyn Error>> {
    let whole = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let reviewing = whole.reviewing(PART_2).ok_or("no review server")?;
    let running = crate::ai::start(reviewing).ok_or("no server")?;
    let config = Config {
        url: format!("http://{}/mcp", running.address),
        address: running.address,
        token: running.token.to_string(),
    };
    Ok((connect(&config).await?, running))
}

/// A skill the model asks for that is not there is answered with a refusal and is no failure of the
/// run: a consistency check does not end as unavailable for it.
#[test]
fn a_refused_skill_read_does_not_void_the_run() -> Test {
    let run = opened()?;
    let whole = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let reviewing = whole.reviewing(PART_2).ok_or("no review server")?;
    let (refused, outcome) = reviewing.call_as_agent(
        "read_skill",
        json!({ "name": "nada" })
            .as_object()
            .cloned()
            .unwrap_or_default(),
    );
    assert_eq!(refused.is_error, Some(true));
    assert_eq!(outcome, Some(crate::payload::ReviewStage::Error));
    let (_, listed) = reviewing.call_as_agent("list_skills", serde_json::Map::new());
    assert_eq!(listed, Some(crate::payload::ReviewStage::Error));
    // A refused read of anything else is told to the model the same way (round 6, refused-reads-in-reviews)...
    let (other, outcome) = reviewing.call_as_agent("read_root", serde_json::Map::new());
    assert_eq!(other.is_error, Some(true));
    assert_eq!(outcome, Some(crate::payload::ReviewStage::Error));
    // ...and so is a proposal with something wrong in it: the model corrects it and goes on.
    let (wrong, proposal) = reviewing.call_as_agent("propose_comment", serde_json::Map::new());
    assert_eq!(wrong.is_error, Some(true));
    assert_eq!(proposal, Some(crate::payload::ReviewStage::Error));
    Ok(())
}

/// claude-live-edges: a read of the part under review that meets the moment a save has moved the file
/// aside is tried once more, and the model gets the text.
#[test]
fn a_read_of_the_reviewed_part_during_a_save_is_tried_once_more() -> Test {
    let run = opened()?;
    let whole = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let reviewing = whole.reviewing(PART_2).ok_or("no review server")?;
    let part = run.space.path().join(WORK).join(PART_2);
    let aside = part.with_file_name(".part-2.md.vivarium-old-1-1");
    fs::rename(&part, &aside)?;
    let (back, there) = (aside.clone(), part.clone());
    crate::ai::on_reading_again(move || {
        let _ = fs::rename(back, there);
    });
    let arguments = json!({ "branch": PART_2 })
        .as_object()
        .cloned()
        .unwrap_or_default();

    let (read, _) = reviewing.call_as_agent("read_branch", arguments.clone());

    assert_ne!(read.is_error, Some(true), "{}", text(&read));
    assert!(text(&read).contains("Cuando la campana dio las diez"));
    // A part that stays away is refused after the second try, and the model is told.
    fs::rename(&part, &aside)?;
    let (refused, _) = reviewing.call_as_agent("read_branch", arguments);
    assert_eq!(refused.is_error, Some(true));
    fs::rename(&aside, &part)?;
    Ok(())
}

/// What `list_skills` answers, as the agent reads it.
async fn listed_skills(client: &Client) -> Result<Value, Box<dyn Error>> {
    let answer = call(client, "list_skills", json!({})).await?;
    Ok(serde_json::from_str::<Value>(&text(&answer))?["skills"].clone())
}

#[tokio::test]
async fn a_review_is_offered_the_skill_tools_and_they_only_read() -> Test {
    let run = opened()?;
    let (client, _server) = reviewing_client(&run).await?;
    let tools = client.peer().list_tools(None).await?.tools;
    for name in ["list_skills", "read_skill"] {
        let tool = tools.iter().find(|tool| tool.name == name).ok_or(name)?;
        let read_only = tool
            .annotations
            .as_ref()
            .and_then(|notes| notes.read_only_hint);
        assert_eq!(read_only, Some(true), "{name} does not say it only reads");
    }
    assert_eq!(listed_skills(&client).await?, json!([]));
    Ok(())
}

#[tokio::test]
async fn a_review_reads_the_authors_skills_and_nothing_outside_them() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    let before = files(run.space.path())?;
    let (client, _server) = reviewing_client(&run).await?;
    assert_eq!(
        listed_skills(&client).await?,
        json!([{
            "name": "oficio",
            "kind": "skill",
            "description": "Úsala al escribir o revisar ficción.",
            "source": "space",
            "mode": "whenNeeded",
            "hidden": false
        }])
    );
    let skill = call(&client, "read_skill", json!({ "name": "oficio" })).await?;
    assert!(text(&skill).contains("Cada observación lleva su cita."));
    let path = json!({ "name": "oficio", "path": "references/reglas.md" });
    let reference = call(&client, "read_skill", path).await?;
    assert_eq!(text(&reference), "Regla 8: cada observación con su cita.\n");
    check_skill_refusals(&client).await?;
    let (after, before) = (files(run.space.path())?, before);
    assert_eq!(
        outside_the_cache(after),
        outside_the_cache(before),
        "reading a skill wrote nothing"
    );
    Ok(())
}

/// A space whose guides are readable and whose other files are not the chat's to read.
fn put_guides(space: &Path) -> Test {
    fs::create_dir_all(space.join("escritura"))?;
    fs::create_dir_all(space.join("marca"))?;
    fs::write(
        space.join("escritura/guia.md"),
        "Cierra la escena en el gesto.\n",
    )?;
    fs::write(
        space.join("origen.md"),
        "# Origen\n\nDe dónde sale cada archivo.\n",
    )?;
    fs::write(space.join("AGENTS.md"), "# Ria\n\nPara otros agentes.\n")?;
    fs::write(space.join("marca/guia.md"), "# Marca\n")?;
    Ok(())
}

#[tokio::test]
async fn a_review_lists_and_reads_the_guides_of_the_craft() -> Test {
    let run = opened()?;
    put_guides(run.space.path())?;
    let (client, _server) = reviewing_client(&run).await?;
    let listed = listed_skills(&client).await?;
    let names: Vec<&str> = listed
        .as_array()
        .ok_or("a list")?
        .iter()
        .filter_map(|skill| skill["name"].as_str())
        .collect();
    assert_eq!(names, ["escritura/guia", "origen"]);
    assert_eq!(listed[0]["kind"], "guide");
    let guide = call(&client, "read_skill", json!({ "name": "escritura/guia" })).await?;
    assert_eq!(text(&guide), "Cierra la escena en el gesto.\n");
    Ok(())
}

#[tokio::test]
async fn a_review_is_refused_the_files_that_address_other_agents_and_changes_nothing() -> Test {
    let run = opened()?;
    put_guides(run.space.path())?;
    let before = files(run.space.path())?;
    let (client, _server) = reviewing_client(&run).await?;
    for name in [
        "AGENTS",
        "AGENTS.md",
        "marca/guia",
        "../AGENTS",
        "escritura/../AGENTS",
    ] {
        let refused = call(&client, "read_skill", json!({ "name": name })).await?;
        assert_eq!(refused.is_error, Some(true), "{name}");
        assert!(!text(&refused).contains("otros agentes"));
    }
    assert_eq!(
        outside_the_cache(files(run.space.path())?),
        outside_the_cache(before)
    );
    Ok(())
}

/// What a snapshot holds of the space apart from the engine's own `.vivarium/` folders.
fn outside_the_cache(snapshot: FileSnapshot) -> FileSnapshot {
    let own = |path: &Path| {
        path.components()
            .any(|part| part.as_os_str() == ".vivarium")
    };
    snapshot
        .into_iter()
        .filter(|(path, _)| !own(path))
        .collect()
}

async fn check_skill_refusals(client: &Client) -> Test {
    for arguments in [
        json!({ "name": "oficio", "path": "scripts/mantener.rb" }),
        json!({ "name": "oficio", "path": "../../secreto.md" }),
        json!({ "name": "oficio", "path": "/etc/hosts" }),
        json!({ "name": "oficio", "path": "references/fuera.md" }),
        json!({ "name": "../skills/oficio" }),
        json!({ "name": "nada" }),
        json!({ "name": "oficio", "extra": 1 }),
    ] {
        let refused = call(client, "read_skill", arguments.clone()).await?;
        assert_eq!(refused.is_error, Some(true), "{arguments}");
        assert!(!text(&refused).contains("fuera de la skill"));
    }
    Ok(())
}

async fn refused_names(client: &Client, name: &str) -> Result<Vec<bool>, Box<dyn Error>> {
    let mut answers = Vec::new();
    for arguments in [
        json!({ "name": name }),
        json!({ "name": name, "path": "references/reglas.md" }),
    ] {
        answers.push(call(client, "read_skill", arguments).await?.is_error == Some(true));
    }
    Ok(answers)
}

#[tokio::test]
async fn a_skill_the_author_turned_off_is_neither_listed_nor_read() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    run.engine
        .set_skill_mode("oficio", crate::SkillMode::Never)?;
    let (client, _server) = reviewing_client(&run).await?;
    assert_eq!(listed_skills(&client).await?, json!([]));
    assert_eq!(refused_names(&client, "oficio").await?, [true, true]);
    run.engine
        .set_skill_mode("oficio", crate::SkillMode::Always)?;
    assert_eq!(listed_skills(&client).await?[0]["mode"], "always");
    assert_eq!(refused_names(&client, "oficio").await?, [false, false]);
    Ok(())
}

#[test]
fn the_modes_of_a_skill_are_only_for_the_skills_of_the_space() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    assert_eq!(run.engine.skills()?.len(), 1);
    assert!(
        run.engine
            .set_skill_mode("nada", crate::SkillMode::Never)
            .is_err()
    );
    run.engine
        .set_skill_mode("oficio", crate::SkillMode::Never)?;
    assert_eq!(run.engine.skills()?[0].mode, crate::SkillMode::Never);
    Ok(())
}

fn put_outside_skills(space: &Path) -> Test {
    for outside in [
        "redes-calendario",
        "piezas-marca-2026",
        "Redes",
        "adredes",
        "marcador",
    ] {
        let folder = space.join("skills").join(outside);
        fs::create_dir_all(&folder)?;
        fs::write(folder.join("SKILL.md"), "---\ndescription: fuera\n---\n")?;
    }
    Ok(())
}

fn hidden_names(run: &Run) -> Result<Vec<String>, Box<dyn Error>> {
    Ok(run
        .engine
        .skills()?
        .into_iter()
        .filter(|skill| skill.hidden)
        .map(|skill| skill.name)
        .collect())
}

#[test]
fn a_skill_with_redes_or_marca_as_one_of_its_words_is_hidden_by_default() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    put_outside_skills(run.space.path())?;
    assert_eq!(
        hidden_names(&run)?,
        ["Redes", "piezas-marca-2026", "redes-calendario"],
        "any word counts, a word inside another does not"
    );
    Ok(())
}

#[test]
fn an_explicit_choice_wins_over_the_default_and_only_what_differs_is_kept() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    put_outside_skills(run.space.path())?;
    run.engine.set_skill_hidden("redes-calendario", false)?;
    run.engine.set_skill_hidden("oficio", true)?;
    assert_eq!(
        hidden_names(&run)?,
        ["Redes", "oficio", "piezas-marca-2026"]
    );
    run.engine.set_skill_hidden("oficio", false)?;
    assert!(run.engine.set_skill_hidden("nada", true).is_err());
    let kept: Value =
        serde_json::from_slice(&fs::read(run.space.path().join(".vivarium/space.json"))?)?;
    assert_eq!(kept["hiddenSkills"], json!({ "redes-calendario": false }));
    Ok(())
}

async fn offered_names(client: &Client) -> Result<Vec<String>, Box<dyn Error>> {
    let all = listed_skills(client).await?;
    let names = all.as_array().into_iter().flatten();
    Ok(names
        .filter_map(|skill| skill["name"].as_str().map(str::to_owned))
        .collect())
}

#[tokio::test]
async fn a_hidden_skill_is_not_listed_whatever_its_mode() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    put_outside_skills(run.space.path())?;
    run.engine
        .set_skill_mode("redes-calendario", crate::SkillMode::Always)?;
    run.engine.set_skill_hidden("oficio", true)?;
    let (client, _server) = reviewing_client(&run).await?;
    assert_eq!(offered_names(&client).await?, ["adredes", "marcador"]);
    Ok(())
}

#[tokio::test]
async fn a_hidden_skill_is_refused_by_name_and_with_a_path_until_it_is_shown() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    put_outside_skills(run.space.path())?;
    run.engine.set_skill_hidden("oficio", true)?;
    let (client, _server) = reviewing_client(&run).await?;
    for hidden in ["redes-calendario", "oficio"] {
        assert_eq!(refused_names(&client, hidden).await?, [true, true]);
    }
    run.engine.set_skill_hidden("oficio", false)?;
    assert_eq!(refused_names(&client, "oficio").await?, [false, false]);
    Ok(())
}

#[tokio::test]
async fn the_work_serving_the_open_comments_offers_no_skills() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    let client = run.client().await?;
    assert_eq!(client.peer().list_tools(None).await?.tools.len(), 6);
    assert_eq!(
        call(&client, "read_skill", json!({ "name": "oficio" }))
            .await?
            .is_error,
        Some(true)
    );
    Ok(())
}

// ── a part's header image ─────────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn a_tool_reads_a_part_with_its_header_image_said_in_brackets_and_never_the_picture() -> Test
{
    let run = started()?;
    let file = run.space.path().join(WORK).join(PART_2);
    let source = fs::read_to_string(&file)?;
    fs::write(
        &file,
        vivarium_core::with_part_cover_alt(
            &vivarium_core::with_part_cover(&source, Some("part-2.assets/c.png"))
                .unwrap_or_default(),
            "El faro al amanecer",
        )
        .unwrap_or_default(),
    )?;
    run.open_work()?;
    let client = run.client().await?;
    let prose = text(&call(&client, "read_branch", json!({ "branch": PART_2 })).await?);
    assert!(
        prose.starts_with("[imagen de cabecera: El faro al amanecer]\n\n"),
        "{prose}"
    );
    assert!(
        !prose.contains("assets") && !prose.contains("c.png"),
        "{prose}"
    );
    assert!(
        prose.ends_with(prose_of(&fs::read_to_string(&file)?)),
        "the prose follows the line"
    );
    Ok(())
}
