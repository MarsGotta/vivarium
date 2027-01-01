//! The AI on the phone, always run by the Mac: a real Mac (the engine's hub with an engine behind it) and a real phone (the bridge's
//! functions), over real sockets, with the repo's fake Claude Code (`tests/whole/support/fake-claude.mjs`, no model and no login).
//! A message round trip with the run's progress, a proposal accepted on the phone and written by the Mac with the exact text, a
//! rejection that leaves its reason on the Mac, a request queued while the Mac is away and sent once, and phones the Mac refuses.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Value, json};
use vivarium_engine::{Agents, Engine, Hub, HubConfig, PairingPayload};
use vivarium_mobile::{
    DeviceIdentity, MacLink, SaveOutcome, Space, confirmation_digits, new_device_identity,
    pair_with_mac,
};

type Tested = Result<(), Box<dyn std::error::Error>>;

const BRANCH: &str = "branches/ep3-harvest-festival/ch-05-iris/part-2.md";
const ROOT_FILE: &str = "tidewater/roots/relationships/nora-iris.md";
const NAME: &str = "iPhone de prueba";
/// Only a guard against a hang: what is waited for comes long before, also with the machine busy.
const HUNG: Duration = Duration::from_secs(120);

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
    // It outlives every test of this binary, so it is in Cargo's folder for them and each run makes it anew.
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fake-claude-ai");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder)?;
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
    // The stand-in proposes once in its folder, which every test of this program shares.
    for left in ["finish", "proposed"] {
        let _ = std::fs::remove_file(fake.join(left));
    }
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
        let hung = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while std::time::Instant::now() < hung {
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

/// Vivarium opened on the Mac: a new engine with the space open, and the hub with what it keeps in its own folder.
fn open_mac(
    mac_space: &Path,
    hub_folder: &Path,
) -> Result<(Hub, Engine), Box<dyn std::error::Error>> {
    let (events, _events) = std::sync::mpsc::channel();
    let engine = Engine::start(events, || "2026-12-21T10:00:00Z".to_owned())?;
    engine.open_space(mac_space);
    // The fake Claude checks that the run's fixed layer waits in the app's cache, as on the Mac.
    let home = std::env::var("HOME")?;
    engine.set_cache_dir(&Path::new(&home).join("Library/Caches/vivarium-mobile-ai-test"));
    let hub = Hub::open(HubConfig {
        folder: hub_folder.join("hub"),
        name: "Mac de prueba".to_owned(),
        agents: Arc::new(|| Agents {
            claude: true,
            codex: false,
        }),
        clock: Arc::new(SystemTime::now),
        on_change: Arc::new(|| {}),
        host: Some(Arc::new(engine.clone())),
    })?;
    Ok((hub, engine))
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
    let (mac_space, hub_folder) = (mac_space()?, tempfile::tempdir()?);
    let (hub, engine) = open_mac(mac_space.path(), hub_folder.path())?;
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

/// The author quits Vivarium on the Mac and opens it again.
fn mac_opened_again(world: World) -> Result<World, Box<dyn std::error::Error>> {
    world.engine.shutdown();
    drop((world.hub, world.engine));
    let (hub, engine) = open_mac(world.mac_space.path(), world._hub_folder.path())?;
    let mut link = world.link;
    link.port = hub.port().ok_or("no port")?;
    Ok(World {
        engine,
        hub,
        link,
        ..world
    })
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
    send_about(text, Value::Null)
}

/// A question about the words she selected in the part.
fn send_about(text: &str, selection: Value) -> String {
    json!({
        "type": "send", "id": "", "workId": "tidewater",
        "request": { "kind": "send", "conversationId": null, "branchId": BRANCH, "text": text,
            "selection": selection, "model": null, "panel": null, "prepare": null }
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
    let hung = Instant::now() + HUNG;
    while Instant::now() < hung {
        let call =
            json!({"type": "watch", "workId": "tidewater", "conversationId": id, "seen": seen});
        let reply = ask(world, call).await?;
        assert_eq!(reply["type"], "progress", "{reply}");
        seen = reply["version"].as_u64().ok_or("no version")?;
        versions.push(reply.clone());
        if enough(&reply) {
            return Ok(versions);
        }
        // The Mac answers at once while it is not answering that conversation yet.
        tokio::time::sleep(Duration::from_millis(25)).await;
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
    // Opened again, the conversation is as it was left, not as it was when its reply ended.
    let again = watch_from_the_start(&world, &id).await?;
    let shown = &again["conversation"]["turns"][0]["proposals"][1]["status"];
    assert_eq!((shown, &again["done"]), (&json!("rejected"), &json!(true)));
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
    let request = draft_request(world)?;
    world
        .space
        .ai_enqueue(request.to_string(), BRANCH.to_owned())?;
    written_by_the_mac(world, fake).await
}

/// Sends the draft that waits and gives it back once the Mac has written it.
async fn written_by_the_mac(
    world: &World,
    fake: &Path,
) -> Result<Value, Box<dyn std::error::Error>> {
    configure(fake, "draft-first")?;
    let flushed = flush(world).await?;
    assert_eq!(flushed["sent"][0]["conversationId"], "draft", "{flushed}");
    let hung = Instant::now() + HUNG;
    while Instant::now() < hung {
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

/// The part as an editor holds it: a paragraph written there has a name that nobody but that editor and its engine know.
struct Writing {
    blocks: Vec<Value>,
    revision: String,
}

impl Writing {
    fn on_the_phone(world: &World) -> Result<Self, Box<dyn std::error::Error>> {
        let part = world
            .space
            .open_part("tidewater".to_owned(), BRANCH.to_owned())?;
        Ok(Self {
            blocks: serde_json::from_str(&part.blocks_json)?,
            revision: part.revision,
        })
    }

    /// She writes a paragraph above all the others.
    fn above(&mut self, text: &str) {
        let id = format!("suyo-{}", self.blocks.len());
        let runs = json!([{"text": text, "bold": false, "italic": false}]);
        self.blocks
            .insert(0, json!({"kind": "paragraph", "id": id, "runs": runs}));
    }

    /// The same, on the phone, which saves it.
    fn saved_above(&mut self, world: &World, text: &str) -> Tested {
        self.above(text);
        let saved = world.space.save_part(
            "tidewater".to_owned(),
            BRANCH.to_owned(),
            serde_json::to_string(&self.blocks)?,
            self.revision.clone(),
            false,
            None,
        )?;
        let SaveOutcome::Saved { revision, .. } = saved else {
            return Err("the save was not made".into());
        };
        self.revision = revision;
        Ok(())
    }

    /// The paragraph that says this, as the editor names it, and where the words end in it.
    fn at(&self, words: &str) -> Result<(String, usize), Box<dyn std::error::Error>> {
        self.blocks
            .iter()
            .find_map(|block| {
                let text = block["runs"][0]["text"].as_str()?;
                let end = text.find(words)? + words.len();
                Some((
                    block["id"].as_str()?.to_owned(),
                    text[..end].encode_utf16().count(),
                ))
            })
            .ok_or_else(|| format!("no paragraph says «{words}»").into())
    }

    /// She asks for a draft with the caret after these words.
    fn draft_asked_after(&self, world: &World, words: &str) -> Tested {
        let (block, offset) = self.at(words)?;
        let request = draft_call(json!({
            "kind": "request", "cursor": {"blockId": block, "offset": offset},
            "direction": "Iris sube al faro.", "model": null,
        }));
        world
            .space
            .ai_enqueue(request.to_string(), BRANCH.to_owned())?;
        Ok(())
    }

    /// These words, selected.
    fn selected(&self, words: &str) -> Result<Value, Box<dyn std::error::Error>> {
        let (block, end) = self.at(words)?;
        let start = end - words.encode_utf16().count();
        Ok(json!({
            "revision": self.revision,
            "ranges": [{"blockId": block, "start": start, "end": end}],
        }))
    }
}

/// The Mac's text of the part once it has written the draft that waits and she has accepted it.
async fn text_with_the_draft(
    world: &World,
    fake: &Path,
) -> Result<String, Box<dyn std::error::Error>> {
    let state = written_by_the_mac(world, fake).await?;
    let reply = ask(
        world,
        draft_call(json!({"kind": "accept", "id": state["active"]})),
    )
    .await?;
    assert_eq!(reply["type"], "draft", "{reply}");
    Ok(std::fs::read_to_string(
        world.mac_space.path().join("tidewater").join(BRANCH),
    )?)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_draft_asked_for_in_a_paragraph_she_has_just_written_on_the_phone_goes_after_it() -> Tested
{
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    let mut writing = Writing::on_the_phone(&world)?;
    writing.saved_above(&world, "Amaneció despacio.")?;
    writing.draft_asked_after(&world, "Amaneció despacio.")?;
    let text = text_with_the_draft(&world, fake).await?;
    assert!(
        text.contains("Amaneció despacio.\n\nIris dejó el farol."),
        "{text}"
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_draft_goes_where_she_asked_for_it_although_she_writes_above_before_the_mac_is_there()
-> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    let mut writing = Writing::on_the_phone(&world)?;
    writing.saved_above(&world, "Amaneció despacio.")?;
    writing.draft_asked_after(&world, "—Me quedo.")?;
    writing.saved_above(&world, "Nadie había dormido.")?;
    let text = text_with_the_draft(&world, fake).await?;
    assert!(text.contains("—Me quedo.\n\nIris dejó el farol."), "{text}");
    Ok(())
}

/// Asks the team about these words and gives back the ones the Mac took the question to be about, once it is answered.
async fn asked_about(
    world: &World,
    fake: &Path,
    selection: Value,
) -> Result<Value, Box<dyn std::error::Error>> {
    configure(fake, "chat")?;
    world
        .space
        .ai_enqueue(send_about("¿Suena bien?", selection), BRANCH.to_owned())?;
    let flushed = flush(world).await?;
    let id = flushed["sent"][0]["conversationId"]
        .as_str()
        .ok_or("not sent")?;
    let versions = follow(world, id, |reply| reply["done"] == true).await?;
    let turn = &versions[versions.len() - 1]["conversation"]["turns"][0];
    assert_eq!(turn["stage"], "done", "{turn}");
    Ok(turn["quote"].clone())
}

#[tokio::test(flavor = "multi_thread")]
async fn the_words_she_selects_on_the_phone_are_the_ones_the_team_is_asked_about() -> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    let mut writing = Writing::on_the_phone(&world)?;
    writing.saved_above(&world, "Amaneció despacio.")?;
    for words in ["El muelle olía a sal", "Amaneció despacio."] {
        assert_eq!(
            asked_about(&world, fake, writing.selected(words)?).await?,
            words
        );
    }
    Ok(())
}

/// How the readings the phone asked for ended.
async fn read_to_the_end(world: &World) -> Result<Value, Box<dyn std::error::Error>> {
    let call = json!({"type": "reading", "workId": "tidewater", "branchId": BRANCH});
    let hung = Instant::now() + HUNG;
    while Instant::now() < hung {
        let state = ask(world, call.clone()).await?;
        if state["running"] == false {
            return Ok(state);
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    Err("the readings did not end".into())
}

#[tokio::test(flavor = "multi_thread")]
async fn the_passage_she_has_read_from_the_phone_is_the_one_she_selected() -> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    let mut writing = Writing::on_the_phone(&world)?;
    writing.saved_above(&world, "Amaneció despacio.")?;
    // The invented assistant fails when what it is given to read does not have these words.
    configure(fake, "reading")?;
    let request = json!({
        "readings": ["writing"], "revision": writing.revision, "model": null,
        "selection": writing.selected("El muelle olía a sal")?,
    });
    let call = json!({"type": "read", "id": "leer-1", "workId": "tidewater", "branchId": BRANCH, "request": request});
    let reply = world
        .space
        .ai_ask(world.link.clone(), call.to_string(), true)
        .await?;
    assert_eq!(
        serde_json::from_str::<Value>(&reply)?["type"],
        "started",
        "{reply}"
    );
    let ended = read_to_the_end(&world).await?;
    assert_eq!(ended["progress"][0]["stage"], "done", "{ended}");
    Ok(())
}

/// The author writes a paragraph above the others in the desktop's own window, and leaves the part open.
fn written_on_the_desktop(world: &World, text: &str) -> Tested {
    world.engine.open_work("tidewater")?;
    world.engine.serve_work("tidewater");
    let view = world.engine.open_branch("tidewater", BRANCH)?;
    let mut writing = Writing {
        blocks: serde_json::from_value(serde_json::to_value(&view.blocks)?)?,
        revision: view.revision,
    };
    writing.above(text);
    let edits = serde_json::from_value(writing.blocks.into())?;
    world
        .engine
        .save_branch("tidewater", BRANCH, edits, &writing.revision, false, None)?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn where_she_is_on_the_phone_is_found_in_the_part_the_desktop_has_open() -> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    written_on_the_desktop(&world, "Amaneció despacio.")?;
    sync(&world).await?;
    let writing = Writing::on_the_phone(&world)?;
    let words = "El muelle olía a sal";
    assert_eq!(
        asked_about(&world, fake, writing.selected(words)?).await?,
        words
    );
    writing.draft_asked_after(&world, "—Me quedo.")?;
    let text = text_with_the_draft(&world, fake).await?;
    assert!(text.contains("—Me quedo.\n\nIris dejó el farol."), "{text}");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_about_words_the_phone_no_longer_has_open_stays_with_its_reason() -> Tested {
    let world = world().await?;
    let writing = Writing::on_the_phone(&world)?;
    let call = send_about("¿Suena bien?", writing.selected("El muelle olía a sal")?);
    world
        .space
        .open_part("tidewater".to_owned(), OTHER.to_owned())?;
    let kept: Value = serde_json::from_str(&world.space.ai_enqueue(call, BRANCH.to_owned())?)?;
    assert_eq!(kept["state"], "refused", "{kept}");
    assert_eq!(kept["reason"], "stale");
    assert_eq!(kept["text"], "¿Suena bien?");
    // Asked again, it still names no words: the Mac is never asked about others.
    let id = kept["id"].as_str().ok_or("no id")?;
    world.space.ai_dequeue(id.to_owned(), true)?;
    let flushed = flush(&world).await?;
    assert_eq!(flushed["sent"], json!([]), "{flushed}");
    assert_eq!(flushed["waiting"], 0, "{flushed}");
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

/// The desktop goes on with a conversation (or starts one): what its own chat does.
fn ask_on_the_desktop(
    world: &World,
    conversation: Option<&str>,
    text: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    world.engine.open_work("tidewater")?;
    world.engine.serve_work("tidewater");
    world.engine.open_branch("tidewater", BRANCH)?;
    let request = json!({ "kind": "send", "conversationId": conversation, "branchId": BRANCH, "text": text,
        "selection": null, "model": null, "panel": null, "prepare": null });
    Ok(world
        .engine
        .start_chat("tidewater".to_owned(), serde_json::from_value(request)?)?)
}

async fn watch_from_the_start(
    world: &World,
    id: &str,
) -> Result<Value, Box<dyn std::error::Error>> {
    ask(
        world,
        json!({"type": "watch", "workId": "tidewater", "conversationId": id, "seen": 0}),
    )
    .await
}

/// She asked on the phone, went on with the same conversation on the Mac, and opens the chat on the phone while the Mac answers: the
/// phone lists the conversation, sees it is being answered and follows it from the start (`use-chat.ts`, `load`).
#[tokio::test(flavor = "multi_thread")]
async fn a_conversation_continued_on_the_mac_is_followed_as_it_is_now() -> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    let (id, _) = started_chat(&world, fake).await?;
    configure(fake, "chat-documents")?;
    ask_on_the_desktop(&world, Some(&id), "Y ahora desde el Mac")?;
    let listed = ask(
        &world,
        json!({"type": "conversations", "workId": "tidewater"}),
    )
    .await?;
    let turns = |conversation: &Value| conversation["turns"].as_array().map_or(0, Vec::len);
    assert_eq!(turns(&listed["items"][0]), 2, "the phone lists both turns");
    assert_eq!(listed["items"][0]["turns"][1]["stage"], "thinking");
    let followed = watch_from_the_start(&world, &id).await?;
    std::fs::write(fake.join("finish"), "")?;
    assert_eq!(
        (turns(&followed["conversation"]), &followed["done"]),
        (2, &json!(false)),
        "the phone is given the conversation as it was before, and told it is over"
    );
    Ok(())
}

/// A conversation started on the Mac and still being answered, opened on the phone.
#[tokio::test(flavor = "multi_thread")]
async fn a_conversation_started_on_the_mac_is_not_said_to_be_over_while_it_runs() -> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    configure(fake, "chat-documents")?;
    let id = ask_on_the_desktop(&world, None, "Solo desde el Mac")?;
    let followed = watch_from_the_start(&world, &id).await?;
    std::fs::write(fake.join("finish"), "")?;
    assert_eq!(
        followed["conversation"]["turns"][0]["stage"], "thinking",
        "{followed}"
    );
    assert_eq!(
        followed["done"], false,
        "the phone stops following it and shows «Pensando…» for good"
    );
    Ok(())
}

/// With the Mac on the library, she asks on the phone about one part and, once it is answered, about another.
#[tokio::test(flavor = "multi_thread")]
async fn a_message_about_a_second_part_is_sent_once_the_first_is_answered() -> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    started_chat(&world, fake).await?;
    let call = send_call("Sobre la otra parte").replace(BRANCH, OTHER);
    world.space.ai_enqueue(call, OTHER.to_owned())?;
    let mut last = Value::Null;
    let hung = Instant::now() + HUNG;
    while Instant::now() < hung {
        last = flush(&world).await?;
        if last["sent"].as_array().is_some_and(|sent| !sent.is_empty()) {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    let queue = world.space.ai_queue()?;
    let queue: Value = serde_json::from_str(&queue)?;
    Err(format!("never sent: {last}; {}", queue[0]["reason"]).into())
}

fn close_call(id: &str, step: Value) -> Value {
    json!({"type": "close", "id": id, "workId": "tidewater", "branchId": BRANCH, "step": step})
}

/// The root and the «Dónde estamos» the fake's close reads and proposes on, and the fake set to do it.
fn something_to_close(world: &World, fake: &Path) -> Tested {
    configure(fake, "close-hold")?;
    std::fs::write(fake.join("resume"), "")?;
    let work = world.mac_space.path().join("tidewater");
    let root = "---\ntype: Character\ntitle: Iris\n---\n\n# Iris\n\n## Hechos\n\nIris guardó el farol.\n\n## Notas\n\nSin cambios.\n";
    std::fs::write(work.join("roots/characters/iris.md"), root)?;
    let now = "---\ntype: State\n---\n\nNora no suelta las cartas; Iris no se ha fijado en nada.\n";
    std::fs::write(work.join("where-we-are.md"), now)?;
    Ok(())
}

/// The close as the phone reads it once the Mac's team stops working on it.
async fn close_once_prepared(world: &World) -> Result<Value, Box<dyn std::error::Error>> {
    let hung = Instant::now() + HUNG;
    while Instant::now() < hung {
        let close = ask(world, close_call("", json!({"kind": "read"}))).await?;
        if close["running"] == false {
            return Ok(close);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    Err("the close is still being prepared".into())
}

/// «Preparar con la IA» in the close: the Mac's team reads what changed, and its proposals come to the phone's close itself.
#[tokio::test(flavor = "multi_thread")]
async fn a_close_asked_for_on_the_phone_is_prepared_by_the_mac_and_shown_there() -> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    something_to_close(&world, fake)?;
    let before = ask(&world, close_call("", json!({"kind": "read"}))).await?;
    assert_eq!(before["running"], false, "{before}");
    assert_eq!(before["close"]["prepared"], false);
    for _ in 0..2 {
        let asked = ask(&world, close_call("p1", json!({"kind": "prepare"}))).await?;
        assert_eq!(asked["running"], true, "{asked}");
    }
    std::fs::write(fake.join("finish"), "")?;
    let close = close_once_prepared(&world).await?;
    assert_eq!(close["stage"], "done", "{close}");
    assert_eq!(close["close"]["prepared"], true);
    let proposals = close["close"]["proposals"].as_array().ok_or("none")?;
    assert_eq!(proposals.len(), 2, "{close}");
    assert_eq!(proposals[0]["status"], "pending");
    assert_eq!(
        proposals[0]["replacement"],
        "## Hechos\n\nIris guardó el farol.\n\nSe fija en el cordel del abrigo; lo deja estar."
    );
    Ok(())
}

/// She asked from the phone and the Mac quit while its team was writing: once it is back the reply is said to be cut, her question is
/// still there, and the same request, whose answer may have been lost, starts nothing again.
#[tokio::test(flavor = "multi_thread")]
async fn a_mac_that_quits_while_it_answers_leaves_her_question_and_no_reply_that_never_ends()
-> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    configure(fake, "chat-thinking")?;
    let mut call: Value = serde_json::from_str(&send_call("¿Qué sabe Theo del plan?"))?;
    call["id"] = json!("phone-1");
    let started = ask(&world, call.clone()).await?;
    let id = started["conversationId"]
        .as_str()
        .ok_or("not started")?
        .to_owned();
    let world = mac_opened_again(world)?;
    let now = watch_from_the_start(&world, &id).await?;
    assert_eq!(now["done"], true, "{now}");
    let turns = now["conversation"]["turns"].as_array().ok_or("no turns")?;
    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0]["question"], "¿Qué sabe Theo del plan?");
    assert_ne!(turns[0]["stage"], "thinking");
    asked_again_starts_nothing(&world, call, &id).await
}

async fn asked_again_starts_nothing(world: &World, call: Value, id: &str) -> Tested {
    let again = ask(world, call).await?;
    assert_eq!(again["repeated"], true, "{again}");
    assert_eq!(again["conversationId"], id);
    let listed = json!({"type": "conversations", "workId": "tidewater"});
    let listed = ask(world, listed).await?;
    let turns = listed["items"][0]["turns"].as_array().map(Vec::len);
    assert_eq!(turns, Some(1));
    Ok(())
}
