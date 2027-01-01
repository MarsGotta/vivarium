//! The phone's AI entry points that are not a chat, run by the Mac: «Pulir mi voz», «Atribuir con la IA» with the decisions on what
//! it proposed, and «Preguntar sobre esta raíz». A real Mac (the engine's hub with an engine behind it) and a real phone (the bridge's
//! functions), over real sockets, with the repo's fake Claude Code (`tests/whole/support/fake-claude.mjs`, no model and no login).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Value, json};
use vivarium_engine::{Agents, Engine, Hub, HubConfig, PairingPayload};
use vivarium_mobile::{
    DeviceIdentity, MacLink, Space, confirmation_digits, new_device_identity, pair_with_mac,
};

type Tested = Result<(), Box<dyn std::error::Error>>;
type Failing<T> = Result<T, Box<dyn std::error::Error>>;
type Files = Vec<(PathBuf, Vec<u8>)>;

/// The part the fake's chat reads, which the phone's author wrote in last.
const BRANCH: &str = "branches/ep3-harvest-festival/ch-05-iris/part-2.md";
const DOCUMENT: &str = "noche-de-las-luces.md";
const CANON_FILE: &str = "tidewater/canon/noche-de-las-luces.md";
/// The line of the canon document nobody marks, which the fake attributes to «Narradora».
const OPEN_LINE: &str = "l0003";
const NAME: &str = "iPad de prueba";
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
fn fake_claude() -> Failing<&'static Path> {
    if let Some(folder) = FAKE.get() {
        return Ok(folder);
    }
    // It outlives every test of this binary, so it is in Cargo's folder for them and each run makes it anew.
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fake-claude-entries");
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
fn write_fake(folder: &Path) -> Failing<PathBuf> {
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

/// The Mac's author space: Tidewater with the chat's part and outline, and a canon document with a line nobody marks.
fn mac_space() -> Failing<tempfile::TempDir> {
    let space = tempfile::tempdir()?;
    let fixtures = repo().join("fixtures");
    copy(&fixtures.join("tidewater-space"), space.path())?;
    let work = space.path().join("tidewater");
    copy(&fixtures.join("roots"), &work.join("roots"))?;
    copy(
        &fixtures.join("canon-space/tidewater/canon"),
        &work.join("canon"),
    )?;
    std::fs::copy(fixtures.join("chat/part-2.md"), work.join(BRANCH))?;
    std::fs::copy(fixtures.join("chat/outline.md"), work.join("outline.md"))?;
    let author = ["-c", "user.name=Autora", "-c", "user.email=a@example.test"];
    run(
        "git",
        &["init", "--quiet", "--initial-branch=main"],
        space.path(),
    )?;
    run("git", &["add", "-A"], space.path())?;
    let commit = [&author[..], &["commit", "--quiet", "-m", "Primera"]].concat();
    run("git", &commit, space.path())?;
    Ok(space)
}

/// The Mac's engine with the space open, as the desktop runs it.
fn mac_engine(space: &Path) -> Failing<Engine> {
    let (events, _events) = std::sync::mpsc::channel();
    let engine = Engine::start(events, || "2026-12-21T10:00:00Z".to_owned())?;
    engine.open_space(space);
    // The fake Claude checks that the run's fixed layer waits in the app's cache, as on the Mac.
    let home = std::env::var("HOME")?;
    engine.set_cache_dir(&Path::new(&home).join("Library/Caches/vivarium-mobile-ai-test"));
    Ok(engine)
}

fn hub_of(engine: &Engine, folder: &Path) -> Failing<Hub> {
    Ok(Hub::open(HubConfig {
        folder: folder.join("hub"),
        name: "Mac de prueba".to_owned(),
        agents: Arc::new(|| Agents {
            claude: true,
            codex: false,
        }),
        clock: Arc::new(SystemTime::now),
        on_change: Arc::new(|| {}),
        host: Some(Arc::new(engine.clone())),
    })?)
}

async fn pair(hub: &Hub, me: &DeviceIdentity) -> Failing<String> {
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
    let pairing = pair_with_mac(
        me.key_der.clone(),
        me.certificate_der.clone(),
        code,
        NAME.to_owned(),
    );
    let (linked, ()) = tokio::join!(pairing, author);
    Ok(linked?.fingerprint)
}

/// A phone's own empty author space.
fn phone() -> Failing<(tempfile::TempDir, Space)> {
    let folder = tempfile::tempdir()?;
    std::fs::write(
        folder.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    let space = Space::open(folder.path().to_string_lossy().into_owned())?;
    Ok((folder, space))
}

struct World {
    engine: Engine,
    mac_space: tempfile::TempDir,
    _hub_folder: tempfile::TempDir,
    phone_folder: tempfile::TempDir,
    _hub: Hub,
    space: Space,
    link: MacLink,
}

/// A Mac with the space open and a phone paired to it that has made its first copy.
async fn world() -> Failing<World> {
    let mac_space = mac_space()?;
    let engine = mac_engine(mac_space.path())?;
    let hub_folder = tempfile::tempdir()?;
    let hub = hub_of(&engine, hub_folder.path())?;
    let me = new_device_identity(NAME.to_owned())?;
    let fingerprint = pair(&hub, &me).await?;
    let (phone_folder, space) = phone()?;
    let link = MacLink {
        key_der: me.key_der,
        certificate_der: me.certificate_der,
        fingerprint,
        port: hub.port().ok_or("no port")?,
        addresses: vec!["127.0.0.1".to_owned()],
        device_name: NAME.to_owned(),
    };
    let world = World {
        engine,
        mac_space,
        _hub_folder: hub_folder,
        phone_folder,
        _hub: hub,
        space,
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

async fn ask(world: &World, call: &Value, sync_first: bool) -> Failing<Value> {
    let reply = world
        .space
        .ai_ask(world.link.clone(), call.to_string(), sync_first)
        .await?;
    Ok(serde_json::from_str(&reply)?)
}

fn enqueue(world: &World, call: &Value, branch: &str) -> Failing<Value> {
    let queued = world
        .space
        .ai_enqueue(call.to_string(), branch.to_owned())?;
    Ok(serde_json::from_str(&queued)?)
}

async fn flush(world: &World) -> Failing<Value> {
    let flushed = world.space.ai_flush(world.link.clone()).await?;
    Ok(serde_json::from_str(&flushed)?)
}

/// The phone tries a Mac that does not answer: a port nothing listens on.
async fn flush_while_away(world: &World) -> Tested {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    let away = MacLink {
        port: listener.local_addr()?.port(),
        ..world.link.clone()
    };
    drop(listener);
    assert!(
        world.space.ai_flush(away).await.is_err(),
        "no Mac, no request"
    );
    Ok(())
}

fn phone_polish(world: &World) -> Failing<Value> {
    let view: Value = serde_json::from_str(&world.space.voice()?)?;
    Ok(view["polish"].clone())
}

/// Every file of a folder outside `.vivarium/` and `.git/`, with its bytes, sorted by path.
fn text_files(root: &Path) -> Failing<Files> {
    let mut found = Files::new();
    let mut folders = vec![root.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder)? {
            let path = entry?.path();
            let hidden = path.ends_with(".vivarium") || path.ends_with(".git");
            match (hidden, path.is_dir()) {
                (true, _) => {}
                (false, true) => folders.push(path),
                (false, false) => {
                    found.push((path.strip_prefix(root)?.to_owned(), std::fs::read(&path)?))
                }
            }
        }
    }
    found.sort();
    Ok(found)
}

/// What the fake wrote down of the run, once it did, within a deadline.
async fn written_by_the_fake(file: &Path) -> Failing<String> {
    let hung = Instant::now() + HUNG;
    while Instant::now() < hung {
        if let Ok(text) = std::fs::read_to_string(file) {
            return Ok(text);
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Err("the fake wrote nothing".into())
}

// ---------------------------------------------------------------------------------------------------------------------
// «Pulir mi voz»
// ---------------------------------------------------------------------------------------------------------------------

fn polish_call(polish: Option<bool>) -> Value {
    json!({"type": "polish", "id": "", "polish": polish})
}

/// She turns it on while the Mac is away: it waits, and the phone does not pretend it changed.
async fn polish_while_away(world: &World) -> Tested {
    let queued = enqueue(world, &polish_call(Some(true)), "")?;
    assert_eq!(queued["kind"], "polish");
    flush_while_away(world).await?;
    let waiting: Value = serde_json::from_str(&world.space.ai_queue()?)?;
    assert_eq!(waiting[0]["state"], "waiting", "{waiting}");
    assert_eq!(
        phone_polish(world)?,
        false,
        "nothing is faked while it waits"
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn polish_asked_while_the_mac_is_away_waits_and_is_set_by_the_mac_when_they_meet() -> Tested {
    let _turn = TURNS.lock().await;
    let world = world().await?;
    let before = text_files(world.mac_space.path())?;
    polish_while_away(&world).await?;
    let flushed = flush(&world).await?;
    assert_eq!(flushed["sent"][0]["conversationId"], "polish", "{flushed}");
    assert!(world.engine.voice()?.polish, "the Mac carried it out");
    assert_eq!(
        phone_polish(&world)?,
        true,
        "the phone keeps the Mac's answer"
    );
    assert_eq!(world.space.ai_queue()?, "[]");
    // It is a setting of the space: no voice file, nor any other text, changed on the Mac.
    assert_eq!(text_files(world.mac_space.path())?, before);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn polish_read_on_the_phone_says_how_the_mac_keeps_it() -> Tested {
    let _turn = TURNS.lock().await;
    let world = world().await?;
    world.engine.set_voice_polish(true)?;
    let reply = ask(&world, &polish_call(None), false).await?;
    // P14: the answer also brings the voice proposals the Mac holds, which no sync carries to the phone.
    let pending = serde_json::to_value(world.engine.voice()?.pending)?;
    assert!(pending.is_array());
    assert_eq!(
        reply,
        json!({"type": "polish", "polish": true, "pending": pending})
    );
    assert_eq!(phone_polish(&world)?, true);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_polish_request_the_mac_already_carried_out_is_not_carried_out_again() -> Tested {
    let _turn = TURNS.lock().await;
    let world = world().await?;
    let call = json!({"type": "polish", "id": "phone-1", "polish": true});
    assert_eq!(ask(&world, &call, false).await?["polish"], true);
    // She turned it off on the Mac since; the same request, asked again after a lost answer, leaves her choice.
    world.engine.set_voice_polish(false)?;
    assert_eq!(ask(&world, &call, false).await?["polish"], false);
    assert!(!world.engine.voice()?.polish);
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------
// «Atribuir con la IA»
// ---------------------------------------------------------------------------------------------------------------------

fn attribute_call(id: &str) -> Value {
    json!({"type": "attribute", "id": id, "workId": "tidewater", "document": DOCUMENT})
}

fn attribution_call(seen: u64) -> Value {
    json!({"type": "attribution", "workId": "tidewater", "document": DOCUMENT, "seen": seen})
}

fn line_of<'a>(lines: &'a Value, id: &str) -> Option<&'a Value> {
    lines.as_array()?.iter().find(|line| line["id"] == id)
}

/// Follows the attribution the way the phone does, until it ended. Returns every answer it saw.
async fn followed(world: &World) -> Failing<Vec<Value>> {
    let (mut seen, mut answers) = (0_u64, Vec::new());
    let hung = Instant::now() + HUNG;
    while Instant::now() < hung {
        let reply = ask(world, &attribution_call(seen), false).await?;
        assert_eq!(reply["type"], "attribution", "{reply}");
        seen = reply["version"].as_u64().ok_or("no version")?;
        answers.push(reply.clone());
        if reply["running"] == false && reply["stage"].is_string() {
            return Ok(answers);
        }
        // The Mac answers at once while its run has not started yet.
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    Err("the attribution did not end".into())
}

/// Asks the Mac to attribute the document through the queue and lets the held run end once the phone saw it running.
async fn attributed(world: &World, fake: &Path) -> Failing<Vec<Value>> {
    configure(fake, "canon-hold")?;
    assert_eq!(enqueue(world, &attribute_call(""), "")?["kind"], "canon");
    let flushed = flush(world).await?;
    assert_eq!(flushed["sent"][0]["conversationId"], "canon", "{flushed}");
    let running = ask(world, &attribution_call(0), false).await?;
    assert_eq!(running["running"], true, "{running}");
    std::fs::write(fake.join("finish"), "")?;
    let mut answers = vec![running];
    answers.extend(followed(world).await?);
    Ok(answers)
}

/// The phone's own copy of the document: no proposal beside its lines, and no hidden file of the Mac's.
fn the_phone_holds_no_proposal(world: &World) -> Tested {
    let mine: Value = serde_json::from_str(
        &world
            .space
            .canon_document("tidewater".to_owned(), DOCUMENT.to_owned())?,
    )?;
    let open = line_of(&mine["lines"], OPEN_LINE).ok_or("no line")?;
    assert!(open["proposal"].is_null());
    let hidden = world.phone_folder.path().join("tidewater/.vivarium/canon");
    assert!(!hidden.exists());
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn an_attribution_asked_on_the_phone_runs_on_the_mac_and_its_proposals_come_back_in_the_answer()
-> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    let answers = attributed(&world, fake).await?;
    let last = answers.last().ok_or("no answer")?;
    assert_eq!(last["stage"], "done", "{last}");
    let lines = &last["view"]["lines"];
    let proposal = &line_of(lines, OPEN_LINE).ok_or("no line")?["proposal"];
    assert_eq!(proposal["speaker"], "Narradora", "{last}");
    assert!(
        line_of(lines, "l9999").is_none(),
        "a line the document lacks is never kept"
    );
    the_phone_holds_no_proposal(&world)
}

fn decide_line(action: &Value) -> Value {
    json!({"type": "decideLine", "workId": "tidewater", "document": DOCUMENT, "line": OPEN_LINE, "action": action})
}

/// She confirms what the AI proposed, with the names it showed: the Mac writes the line.
async fn confirmed(world: &World) -> Failing<String> {
    let action = json!({"kind": "confirm", "speaker": "Narradora", "addressee": null});
    let reply = ask(world, &decide_line(&action), true).await?;
    let line = line_of(&reply["view"]["lines"], OPEN_LINE).ok_or("no line")?;
    assert_eq!(line["speaker"], "Narradora", "{reply}");
    assert!(line["proposal"].is_null());
    let written = std::fs::read_to_string(world.mac_space.path().join(CANON_FILE))?;
    assert!(
        written.contains("**Narradora**: La marea subía despacio"),
        "{written}"
    );
    Ok(written)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_line_confirmed_on_the_phone_is_written_by_the_mac_and_reaches_the_phone_by_the_sync()
-> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    attributed(&world, fake).await?;
    let on_phone = world.phone_folder.path().join(CANON_FILE);
    let before = std::fs::read_to_string(&on_phone)?;
    let written = confirmed(&world).await?;
    // The phone wrote nothing by itself: the Mac's text reaches it by the next sync.
    assert_eq!(std::fs::read_to_string(&on_phone)?, before);
    sync(&world).await?;
    assert_eq!(std::fs::read_to_string(&on_phone)?, written);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_proposal_left_aside_on_the_phone_leaves_the_line_as_it_is() -> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    attributed(&world, fake).await?;
    let file = world.mac_space.path().join(CANON_FILE);
    let before = std::fs::read_to_string(&file)?;
    let reply = ask(&world, &decide_line(&json!({"kind": "dismiss"})), true).await?;
    let line = line_of(&reply["view"]["lines"], OPEN_LINE).ok_or("no line")?;
    assert!(line["proposal"].is_null(), "{reply}");
    assert!(line["speaker"].is_null());
    assert_eq!(std::fs::read_to_string(&file)?, before);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn an_attribution_asked_again_after_a_lost_answer_starts_no_second_run() -> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    configure(fake, "canon")?;
    let first = ask(&world, &attribute_call("phone-7"), false).await?;
    assert_eq!(first["type"], "attribution", "{first}");
    followed(&world).await?;
    let runs = std::fs::read_to_string(fake.join("pids"))?.lines().count();
    let again = ask(&world, &attribute_call("phone-7"), false).await?;
    assert_eq!(again["running"], false, "{again}");
    let after = std::fs::read_to_string(fake.join("pids"))?.lines().count();
    assert_eq!(after, runs, "the Mac started nothing new");
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------
// «Preguntar sobre esta raíz»
// ---------------------------------------------------------------------------------------------------------------------

/// The part a root's question hangs on: the one she wrote in last in that work, as the phone's `resume` says.
fn last_written(world: &World) -> Failing<String> {
    let part = world.phone_folder.path().join("tidewater").join(BRANCH);
    let later = ["-t", "203001010000", &part.to_string_lossy()];
    run("touch", &later, world.phone_folder.path())?;
    let resume: Value = serde_json::from_str(&world.space.resume("tidewater".to_owned())?)?;
    let follow = resume["follow"]["branchId"].as_str().ok_or("no part")?;
    Ok(follow.to_owned())
}

/// The question the root's page sends: the desktop's words for the root, on that part, with the root's page as the open panel.
fn root_question(part: &str, text: &str) -> Value {
    let request = json!({"kind": "send", "conversationId": null, "branchId": part, "text": text,
        "selection": null, "model": null, "panel": "raiz", "prepare": null});
    json!({"type": "send", "id": "", "workId": "tidewater", "request": request})
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_about_a_root_goes_through_the_chat_on_the_part_she_last_wrote_with_the_root_open()
-> Tested {
    let _turn = TURNS.lock().await;
    let fake = fake_claude()?;
    let world = world().await?;
    configure(fake, "chat-documents")?;
    let _ = std::fs::remove_file(fake.join("chat-message"));
    let part = last_written(&world)?;
    assert_eq!(part, BRANCH);
    let text = "Sobre «Nora Vance»: ¿qué sabe ya de las cartas?";
    enqueue(&world, &root_question(&part, text), &part)?;
    let flushed = flush(&world).await?;
    let id = flushed["sent"][0]["conversationId"].clone();
    let watch = json!({"type": "watch", "workId": "tidewater", "conversationId": id, "seen": 0});
    let reply = ask(&world, &watch, false).await?;
    let turn = &reply["conversation"]["turns"][0];
    assert_eq!(turn["question"], text, "{reply}");
    assert_eq!(turn["branch"]["id"], BRANCH);
    let message = written_by_the_fake(&fake.join("chat-message")).await?;
    assert!(message.contains("- Open panel: raiz"), "{message}");
    std::fs::write(fake.join("finish"), "")?;
    Ok(())
}
