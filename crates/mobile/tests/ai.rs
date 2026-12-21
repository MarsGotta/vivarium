//! The AI on the phone, always run by the Mac: a real Mac (the engine's hub with an engine behind it) and a real phone (the bridge's
//! functions), over real sockets, with the repo's fake Claude Code (`tests/whole/support/fake-claude.mjs`, no model and no login).
//! A message round trip with the run's progress, a proposal accepted on the phone and written by the Mac with the exact text, a
//! rejection that leaves its reason on the Mac, a request queued while the Mac is away and sent once, and phones the Mac refuses.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};
use vivarium_engine::{Agents, Engine, Hub, HubConfig, PairingPayload};
use vivarium_mobile::{
    DeviceIdentity, MacLink, Space, confirmation_digits, new_device_identity, pair_with_mac,
};

type Tested = Result<(), Box<dyn std::error::Error>>;

const BRANCH: &str = "branches/ep3-harvest-festival/ch-05-iris/part-2.md";
const ROOT_FILE: &str = "tidewater/roots/relationships/nora-iris.md";
const NAME: &str = "iPhone de prueba";

/// The fake Claude Code is one folder on the test process's PATH, so the tests that use it take turns.
static TURNS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static FAKE: OnceLock<PathBuf> = OnceLock::new();

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run(program: &str, args: &[&str], folder: &Path) -> Tested {
    let status = Command::new(program)
        .args(args)
        .current_dir(folder)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .status()?;
    status
        .success()
        .then_some(())
        .ok_or("a command failed".into())
}

fn copy(from: &Path, to: &Path) -> Tested {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// A folder holding a `claude` that speaks the CLI and MCP protocols, a login shell that reports it as the PATH, and git.
fn fake_claude() -> Result<&'static Path, Box<dyn std::error::Error>> {
    if let Some(folder) = FAKE.get() {
        return Ok(folder);
    }
    let folder = tempfile::Builder::new()
        .prefix("vivarium-fake-claude-")
        .tempdir()?
        .keep();
    let shell = write_fake(&folder)?;
    // SAFETY: set once, before any thread of this test binary reads them for a run; every test that needs them takes a turn.
    unsafe {
        std::env::set_var("SHELL", &shell);
        std::env::set_var("PATH", "/usr/bin:/bin");
    }
    Ok(FAKE.get_or_init(|| folder))
}

/// Writes the fake's files and returns the login shell.
fn write_fake(folder: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let node = Command::new("sh")
        .args(["-c", "command -v node"])
        .output()?
        .stdout;
    let script = std::fs::read_to_string(repo().join("tests/whole/support/fake-claude.mjs"))?;
    let program = folder.join("claude");
    let shebang = format!("#!{}\n{script}", String::from_utf8(node)?.trim());
    std::fs::write(&program, shebang)?;
    std::fs::write(folder.join("package.json"), r#"{"type":"module"}"#)?;
    let shell = folder.join("login-shell");
    let login = "#!/bin/sh\n[ \"$1\" = -ilc ] && printf \"\\000%s\\000\" \"${0%/*}\"\n";
    std::fs::write(&shell, login)?;
    for executable in [&program, &shell] {
        run("chmod", &["700", &executable.to_string_lossy()], folder)?;
    }
    std::os::unix::fs::symlink("/usr/bin/git", folder.join("git"))?;
    Ok(shell)
}

fn configure(fake: &Path, review: &str) -> Tested {
    let config = json!({
        "state": "connected", "review": review, "otherComment": null, "BRANCH": BRANCH,
        "QUOTE": "El muelle olía a sal", "PROPOSAL": "El muelle olía a salitre",
        "RATIONALE": "El salitre concreta el olor.", "ACCOUNT": "author@example.test",
        "ROOT": "roots/objects/campana.md", "ROOT_NAME": "La campana",
        "MENTIONED_ROOT": "roots/places/muelle.md", "INCOMING_ROOT": "roots/events/salida.md",
        "OUTSIDE_SELECTION_ROOT": "roots/characters/iris.md", "RESETS_AT": 1_796_922_000,
    });
    std::fs::write(fake.join("config.json"), config.to_string())?;
    let _ = std::fs::remove_file(fake.join("finish"));
    Ok(())
}

/// The author space the chat journeys use: Tidewater, with the chat's part and outline.
fn mac_space() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    let space = tempfile::tempdir()?;
    let fixtures = repo().join("fixtures");
    copy(&fixtures.join("tidewater-space"), space.path())?;
    copy(
        &fixtures.join("roots"),
        &space.path().join("tidewater/roots"),
    )?;
    std::fs::copy(
        fixtures.join("chat/part-2.md"),
        space.path().join("tidewater").join(BRANCH),
    )?;
    std::fs::copy(
        fixtures.join("chat/outline.md"),
        space.path().join("tidewater/outline.md"),
    )?;
    run(
        "git",
        &["init", "--quiet", "--initial-branch=main"],
        space.path(),
    )?;
    run("git", &["add", "-A"], space.path())?;
    run(
        "git",
        &[
            "-c",
            "user.name=Autora",
            "-c",
            "user.email=a@example.test",
            "commit",
            "--quiet",
            "-m",
            "Primera",
        ],
        space.path(),
    )?;
    Ok(space)
}

struct World {
    engine: Engine,
    mac_space: tempfile::TempDir,
    _hub_folder: tempfile::TempDir,
    _phone_folder: tempfile::TempDir,
    hub: Hub,
    space: Space,
    me: DeviceIdentity,
    link: MacLink,
}

fn link_of(me: &DeviceIdentity, fingerprint: &str, port: u16) -> MacLink {
    MacLink {
        key_der: me.key_der.clone(),
        certificate_der: me.certificate_der.clone(),
        fingerprint: fingerprint.to_owned(),
        port,
        addresses: vec!["127.0.0.1".to_owned()],
        device_name: NAME.to_owned(),
    }
}

async fn pair(hub: &Hub, me: &DeviceIdentity) -> Result<String, Box<dyn std::error::Error>> {
    hub.open_pairing()?;
    let offer = hub.view().offer.ok_or("no window")?;
    let mut payload: PairingPayload = serde_json::from_str(&offer.payload)?;
    payload.addresses = vec!["127.0.0.1".to_owned()];
    payload.tailscale = Vec::new();
    let code = payload.encode()?;
    let digits = confirmation_digits(me.certificate_der.clone(), code.clone())?;
    let author = async {
        for _ in 0..80 {
            if let Some(asked) = hub.view().confirm {
                assert_eq!(asked.code, digits);
                hub.confirm_pairing();
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    };
    let (linked, ()) = tokio::join!(
        pair_with_mac(
            me.key_der.clone(),
            me.certificate_der.clone(),
            code,
            NAME.to_owned()
        ),
        author
    );
    Ok(linked?.fingerprint)
}

/// The Mac: the engine with the Tidewater space open, and its hub.
fn mac() -> Result<(tempfile::TempDir, tempfile::TempDir, Hub, Engine), Box<dyn std::error::Error>>
{
    let mac_space = mac_space()?;
    let (events, _events) = std::sync::mpsc::channel();
    let engine = Engine::start(events, || "2026-12-21T10:00:00Z".to_owned())?;
    engine.open_space(mac_space.path());
    // The fake Claude checks that the run's fixed layer waits in the app's cache, as on the Mac.
    let home = std::env::var("HOME")?;
    engine.set_cache_dir(&Path::new(&home).join("Library/Caches/vivarium-mobile-ai-test"));
    let hub_folder = tempfile::tempdir()?;
    let hub = Hub::open(HubConfig {
        folder: hub_folder.path().join("hub"),
        name: "Mac de prueba".to_owned(),
        agents: Arc::new(|| Agents {
            claude: true,
            codex: false,
        }),
        clock: Arc::new(SystemTime::now),
        on_change: Arc::new(|| {}),
        sync: Some(Arc::new(engine.clone())),
    })?;
    Ok((mac_space, hub_folder, hub, engine))
}

/// A phone's own empty author space.
fn phone() -> Result<(tempfile::TempDir, Space), Box<dyn std::error::Error>> {
    let folder = tempfile::tempdir()?;
    std::fs::write(
        folder.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    let space = Space::open(folder.path().to_string_lossy().into_owned())?;
    Ok((folder, space))
}

/// A Mac with the Tidewater space open and a phone paired to it that has made its first copy.
async fn world() -> Result<World, Box<dyn std::error::Error>> {
    let (mac_space, hub_folder, hub, engine) = mac()?;
    let me = new_device_identity(NAME.to_owned())?;
    let fingerprint = pair(&hub, &me).await?;
    let (phone_folder, space) = phone()?;
    let link = link_of(&me, &fingerprint, hub.port().ok_or("no port")?);
    let world = World {
        engine,
        mac_space,
        _hub_folder: hub_folder,
        _phone_folder: phone_folder,
        hub,
        space,
        me,
        link,
    };
    sync(&world).await?;
    Ok(world)
}

async fn sync(world: &World) -> Tested {
    let link = world.link.clone();
    world
        .space
        .sync_with_mac(
            link.key_der,
            link.certificate_der,
            link.fingerprint,
            link.port,
            link.addresses,
            link.device_name,
        )
        .await?;
    Ok(())
}

fn send_call(text: &str) -> String {
    json!({
        "type": "send", "id": "", "workId": "tidewater",
        "request": { "kind": "send", "conversationId": null, "branchId": BRANCH, "text": text,
            "selection": null, "model": null, "panel": null, "prepare": null }
    })
    .to_string()
}

async fn ask(world: &World, call: Value) -> Result<Value, Box<dyn std::error::Error>> {
    let reply = world
        .space
        .ai_ask(world.link.clone(), call.to_string(), false)
        .await?;
    Ok(serde_json::from_str(&reply)?)
}

/// Follows a run the way the phone does, until `enough` says what it came for. Returns every version it saw.
async fn follow(
    world: &World,
    id: &str,
    enough: impl Fn(&Value) -> bool,
) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let (mut seen, mut versions) = (0_u64, Vec::new());
    for _ in 0..40 {
        let call =
            json!({"type": "watch", "workId": "tidewater", "conversationId": id, "seen": seen});
        let reply = ask(world, call).await?;
        assert_eq!(reply["type"], "progress", "{reply}");
        seen = reply["version"].as_u64().ok_or("no version")?;
        versions.push(reply.clone());
        if enough(&reply) {
            return Ok(versions);
        }
    }
    Err("the run did not get there".into())
}

/// Asks the Mac something through the queue and returns the conversation it started, with the run held until `finish`.
async fn started_chat(
    world: &World,
    fake: &Path,
) -> Result<(String, Vec<Value>), Box<dyn std::error::Error>> {
    configure(fake, "chat-documents")?;
    world.space.ai_enqueue(
        send_call("¿Cómo podría Theo descubrir el plan?"),
        BRANCH.to_owned(),
    )?;
    let flushed: Value = serde_json::from_str(&world.space.ai_flush(world.link.clone()).await?)?;
    let id = flushed["sent"][0]["conversationId"]
        .as_str()
        .ok_or("not sent")?
        .to_owned();
    let thinking = follow(world, &id, |reply| {
        reply["conversation"]["turns"][0]["stage"] == "thinking"
    })
    .await?;
    assert!(!thinking.is_empty());
    std::fs::write(fake.join("finish"), "")?;
    let done = follow(world, &id, |reply| reply["done"] == true).await?;
    Ok((id, done))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_goes_to_the_mac_and_its_run_comes_back_event_by_event() -> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    let (id, versions) = started_chat(&world, fake).await?;
    let last = &versions[versions.len() - 1]["conversation"];
    assert_eq!(last["id"], id.as_str());
    assert_eq!(
        last["turns"][0]["question"],
        "¿Cómo podría Theo descubrir el plan?"
    );
    assert_eq!(
        last["turns"][0]["proposals"].as_array().map(Vec::len),
        Some(3)
    );
    assert!(
        last["turns"][0]["answer"]
            .as_str()
            .is_some_and(|text| text.contains("campana"))
    );
    // The conversation can be listed and reopened.
    let listed = ask(
        &world,
        json!({"type": "conversations", "workId": "tidewater"}),
    )
    .await?;
    assert_eq!(listed["items"][0]["id"], id.as_str());
    let reopened = ask(
        &world,
        json!({"type": "conversation", "workId": "tidewater", "conversationId": id}),
    )
    .await?;
    assert_eq!(
        reopened["conversation"]["turns"][0]["proposals"][0]["status"],
        "open"
    );
    Ok(())
}

fn decide(id: &str, proposal: &Value, action: Value) -> Value {
    json!({"type": "decide", "workId": "tidewater", "conversationId": id, "proposalId": proposal["id"], "action": action})
}

/// Accepts the first proposal of the run with the exact text it shows, and returns the Mac's file before and after.
async fn accept_first(
    world: &World,
    id: &str,
    versions: &[Value],
) -> Result<(String, String, String), Box<dyn std::error::Error>> {
    let proposal = versions[versions.len() - 1]["conversation"]["turns"][0]["proposals"][0].clone();
    let replacement = proposal["replacement"]
        .as_str()
        .ok_or("no text")?
        .to_owned();
    let file = world.mac_space.path().join(ROOT_FILE);
    let before = std::fs::read_to_string(&file)?;
    assert!(!before.contains(&replacement));
    let action = json!({"kind": "accept", "shown": proposal, "replacement": replacement});
    let reply = ask(world, decide(id, &proposal, action)).await?;
    assert_eq!(
        reply["conversation"]["turns"][0]["proposals"][0]["status"], "accepted",
        "{reply}"
    );
    Ok((before, std::fs::read_to_string(&file)?, replacement))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_proposal_accepted_on_the_phone_is_written_by_the_mac_with_the_exact_text_and_reaches_the_phone()
-> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    let (id, versions) = started_chat(&world, fake).await?;
    let (before, written, replacement) = accept_first(&world, &id, &versions).await?;
    assert!(
        written.contains(&replacement),
        "the Mac wrote the exact text"
    );
    // The phone had not changed: the Mac's file reaches it by the next sync, and the phone wrote nothing of it by itself.
    let on_phone = world._phone_folder.path().join(ROOT_FILE);
    assert_eq!(std::fs::read_to_string(&on_phone)?, before);
    sync(&world).await?;
    assert_eq!(std::fs::read_to_string(&on_phone)?, written);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_rejection_leaves_its_reason_on_the_mac_and_changes_no_text() -> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    let (id, versions) = started_chat(&world, fake).await?;
    let proposal = versions[versions.len() - 1]["conversation"]["turns"][0]["proposals"][1].clone();
    let outline = std::fs::read_to_string(world.mac_space.path().join("tidewater/outline.md"))?;
    let action = json!({"kind": "reject", "reason": "Prefiero el muelle"});
    let reply = ask(&world, decide(&id, &proposal, action)).await?;
    assert_eq!(
        reply["conversation"]["turns"][0]["proposals"][1]["status"], "rejected",
        "{reply}"
    );
    assert_eq!(
        std::fs::read_to_string(world.mac_space.path().join("tidewater/outline.md"))?,
        outline
    );
    let log = std::fs::read_to_string(
        world
            .mac_space
            .path()
            .join("tidewater/.vivarium/decisions.jsonl"),
    )?;
    assert!(
        log.contains("rejectChatProposal") && log.contains("Prefiero el muelle"),
        "{log}"
    );
    Ok(())
}

/// Asks while the Mac is away, and checks that the request waits with its state.
async fn ask_while_away(world: &World) -> Result<Value, Box<dyn std::error::Error>> {
    let queued: Value = serde_json::from_str(
        &world
            .space
            .ai_enqueue(send_call("Ahora no estás"), BRANCH.to_owned())?,
    )?;
    let away = MacLink {
        port: closed_port()?,
        ..world.link.clone()
    };
    assert!(
        world.space.ai_flush(away).await.is_err(),
        "no Mac, no request"
    );
    let waiting: Value = serde_json::from_str(&world.space.ai_queue()?)?;
    assert_eq!(waiting[0]["id"], queued["id"]);
    assert_eq!(waiting[0]["state"], "waiting");
    Ok(queued)
}

async fn flush(world: &World) -> Result<Value, Box<dyn std::error::Error>> {
    Ok(serde_json::from_str(
        &world.space.ai_flush(world.link.clone()).await?,
    )?)
}

/// The same request again: the Mac names what the first started and starts nothing.
async fn asked_twice(world: &World, queued: &Value, flushed: &Value) -> Tested {
    let repeated = ask(world, serde_json::from_str(&queued["call"].to_string())?).await?;
    assert_eq!(repeated["repeated"], true, "{repeated}");
    assert_eq!(
        repeated["conversationId"],
        flushed["sent"][0]["conversationId"]
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn what_is_asked_while_the_mac_is_away_waits_and_is_sent_once_when_it_comes_back() -> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    configure(fake, "chat-documents")?;
    let queued = ask_while_away(&world).await?;
    let flushed = flush(&world).await?;
    assert_eq!(flushed["sent"].as_array().map(Vec::len), Some(1));
    // Asked again, the queue is empty and the Mac, which knows the request by its id, starts nothing new.
    assert_eq!(
        flush(&world).await?["sent"].as_array().map(Vec::len),
        Some(0)
    );
    asked_twice(&world, &queued, &flushed).await?;
    std::fs::write(fake.join("finish"), "")?;
    let listed = ask(
        &world,
        json!({"type": "conversations", "workId": "tidewater"}),
    )
    .await?;
    assert_eq!(listed["items"].as_array().map(Vec::len), Some(1));
    Ok(())
}

/// A port nothing listens on.
fn closed_port() -> Result<u16, Box<dyn std::error::Error>> {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    Ok(listener.local_addr()?.port())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_that_is_not_paired_or_was_removed_is_refused() -> Tested {
    let _turn = TURNS.lock().await;
    let world = world().await?;
    let call = json!({"type": "conversations", "workId": "tidewater"}).to_string();
    assert!(
        world
            .space
            .ai_ask(world.link.clone(), call.clone(), false)
            .await
            .is_ok()
    );
    // A phone the Mac never paired.
    let stranger = new_device_identity("Intruso".to_owned())?;
    let link = link_of(&stranger, &world.link.fingerprint, world.link.port);
    assert!(world.space.ai_ask(link, call.clone(), false).await.is_err());
    // The one that was paired, once the author removes it on the Mac.
    world.hub.remove_device(&world.me.fingerprint);
    assert!(
        world
            .space
            .ai_ask(world.link.clone(), call, false)
            .await
            .is_err()
    );
    Ok(())
}

fn draft_call(action: Value) -> Value {
    json!({"type": "draft", "id": "", "workId": "tidewater", "branchId": BRANCH, "action": action})
}

/// The request for a draft that starts at the top of the part, as the phone sends it from the editor's caret.
fn draft_request(world: &World) -> Result<Value, Box<dyn std::error::Error>> {
    let part = world
        .space
        .open_part("tidewater".to_owned(), BRANCH.to_owned())?;
    let blocks: Value = serde_json::from_str(&part.blocks_json)?;
    let cursor = json!({"blockId": blocks[0]["id"], "offset": 0});
    Ok(draft_call(
        json!({"kind": "request", "cursor": cursor, "direction": "Iris sube al faro.", "model": null}),
    ))
}

/// Asks the Mac for a draft through the queue and waits until it has written one.
async fn drafted(world: &World, fake: &Path) -> Result<Value, Box<dyn std::error::Error>> {
    configure(fake, "draft-first")?;
    let request = draft_request(world)?;
    world
        .space
        .ai_enqueue(request.to_string(), BRANCH.to_owned())?;
    let flushed = flush(world).await?;
    assert_eq!(flushed["sent"][0]["conversationId"], "draft", "{flushed}");
    for _ in 0..60 {
        let call = json!({"type": "draftState", "workId": "tidewater", "branchId": BRANCH});
        let state = ask(world, call).await?["state"].clone();
        if state["versions"][0].is_object() && state["stage"] != "thinking" {
            return Ok(state);
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    Err("the draft was not written".into())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_draft_the_mac_writes_is_accepted_on_the_phone_and_reaches_it_by_the_next_sync() -> Tested
{
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    let state = drafted(&world, fake).await?;
    let id = state["active"]
        .as_str()
        .ok_or("no active draft")?
        .to_owned();
    assert_eq!(
        state["versions"][0]["paragraphs"][0][0]["text"],
        "Iris dejó el farol."
    );
    let part = world._phone_folder.path().join("tidewater").join(BRANCH);
    assert!(!std::fs::read_to_string(&part)?.contains("Iris dejó el farol."));
    let accepted = ask(&world, draft_call(json!({"kind": "accept", "id": id}))).await?;
    assert_eq!(accepted["type"], "draft", "{accepted}");
    assert!(
        std::fs::read_to_string(world.mac_space.path().join("tidewater").join(BRANCH))?
            .contains("Iris dejó el farol.")
    );
    sync(&world).await?;
    assert!(std::fs::read_to_string(&part)?.contains("Iris dejó el farol."));
    Ok(())
}

const OTHER: &str = "branches/ep3-harvest-festival/ch-05-iris/part-1.md";

/// The phone asks about part 1 while the desktop has part 2 open: the request waits, with the reason.
async fn ask_about_the_other_part(world: &World) -> Tested {
    let call = send_call("Sobre la otra parte").replace(BRANCH, OTHER);
    world.space.ai_enqueue(call, OTHER.to_owned())?;
    let flushed = flush(world).await?;
    assert_eq!(flushed["busy"], true, "{flushed}");
    let queue: Value = serde_json::from_str(&world.space.ai_queue()?)?;
    assert_eq!(queue[0]["state"], "waiting");
    let why = queue[0]["reason"].as_str().unwrap_or_default();
    assert!(why.starts_with("busy"), "{queue}");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_request_while_the_desktop_has_another_part_open_leaves_it_open_and_waits() -> Tested
{
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    configure(fake, "chat-documents")?;
    world.engine.open_work("tidewater")?;
    world.engine.serve_work("tidewater");
    let view = world.engine.open_branch("tidewater", BRANCH)?;
    ask_about_the_other_part(&world).await?;
    // Its open part is still part 2, and its next save lands there.
    assert!(world.engine.part_words("tidewater", BRANCH).is_ok());
    assert!(world.engine.part_words("tidewater", OTHER).is_err());
    // A save aimed at the part the phone asked about is refused: nothing moved the desktop's open part.
    let elsewhere =
        world
            .engine
            .save_branch("tidewater", OTHER, Vec::new(), &view.revision, false, None);
    assert!(elsewhere.is_err());
    // Reading the work's conversations names no part and does not move it either.
    let listed = ask(
        &world,
        json!({"type": "conversations", "workId": "tidewater"}),
    )
    .await?;
    assert_eq!(listed["type"], "conversations", "{listed}");
    assert!(world.engine.part_words("tidewater", BRANCH).is_ok());
    Ok(())
}
