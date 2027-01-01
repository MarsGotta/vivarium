//! Ajustes and «Añadir parte» through the bridge, with a real Mac (the engine's hub with an engine behind it) and a real phone, over
//! real sockets. The models of the tasks and her own dictionary are the Mac's: read and changed there through the hub, kept on the
//! phone as the Mac answered, waiting in the queue while the Mac is away. The look of the app and of her text are each device's own,
//! kept in the space's settings by the desktop's functions. A part added on the phone reaches the Mac with the next sync.
//!
//! The Mac asks whether Codex is connected, as its own Ajustes does: the test's login shell names only git and the repo's fake Claude
//! Code, so no real Claude or Codex is ever reached.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};
use vivarium_engine::{Agents, Engine, Hub, HubConfig, PairingPayload, SpellingEdit};
use vivarium_mobile::{
    DeviceIdentity, MacLink, Reviewed, Space, confirmation_digits, new_device_identity,
    pair_with_mac,
};

type Tested = Result<(), Box<dyn std::error::Error>>;
type Failing<T> = Result<T, Box<dyn std::error::Error>>;

const NAME: &str = "iPhone de prueba";
const WORK: &str = "tidewater";

/// The tests change the process's login shell, so they take turns.
static TURNS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static SHELL: OnceLock<PathBuf> = OnceLock::new();

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn git(root: &Path, args: &[&str]) -> Failing<String> {
    let out = Command::new("git")
        .args(["-c", "user.name=Autora", "-c", "user.email=a@example.test"])
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()?;
    if !out.status.success() {
        return Err(format!("git {args:?}: {}", String::from_utf8_lossy(&out.stderr)).into());
    }
    Ok(String::from_utf8(out.stdout)?)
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

/// A login shell whose PATH holds git and nothing else: the Mac finds no Codex, as on a Mac without it.
fn quiet_shell() -> Failing<()> {
    if SHELL.get().is_some() {
        return Ok(());
    }
    // It outlives every test of this binary, so it is in Cargo's folder for them and each run makes it anew.
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("shell-settings");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder)?;
    let shell = folder.join("login-shell");
    std::fs::write(
        &shell,
        "#!/bin/sh\n[ \"$1\" = -ilc ] && printf \"\\000%s\\000\" \"${0%/*}\"\n",
    )?;
    let status = Command::new("chmod")
        .args(["700", &shell.to_string_lossy()])
        .status()?;
    if !status.success() {
        return Err("chmod failed".into());
    }
    std::os::unix::fs::symlink("/usr/bin/git", folder.join("git"))?;
    // SAFETY: set once, before any thread of this test binary reads them; every test that needs them takes a turn.
    unsafe {
        std::env::set_var("SHELL", &shell);
        std::env::set_var("PATH", "/usr/bin:/bin");
    }
    let _ = SHELL.set(shell);
    Ok(())
}

/// The Mac's author space: the invented Tidewater of the phone's journeys, kept in git.
fn mac_space() -> Failing<tempfile::TempDir> {
    let space = tempfile::tempdir()?;
    copy(&repo().join("fixtures/mobile-space"), space.path())?;
    git(space.path(), &["init", "--quiet", "--initial-branch=main"])?;
    git(space.path(), &["add", "-A"])?;
    git(space.path(), &["commit", "--quiet", "-m", "Primera"])?;
    Ok(space)
}

fn mac_engine(space: &Path) -> Failing<Engine> {
    let (events, inbox) = std::sync::mpsc::channel();
    std::thread::spawn(move || for _ in inbox {});
    let engine = Engine::start(events, || "2026-12-21T10:00:00Z".to_owned())?;
    engine.open_space(space);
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

struct World {
    engine: Engine,
    mac_space: tempfile::TempDir,
    _hub_folder: tempfile::TempDir,
    phone_folder: tempfile::TempDir,
    _hub: Hub,
    space: Space,
    link: MacLink,
}

/// The Mac: its space open in its engine, behind its hub.
struct Mac {
    engine: Engine,
    space: tempfile::TempDir,
    folder: tempfile::TempDir,
    hub: Hub,
}

fn the_mac() -> Failing<Mac> {
    quiet_shell()?;
    let space = mac_space()?;
    let engine = mac_engine(space.path())?;
    let folder = tempfile::tempdir()?;
    let hub = hub_of(&engine, folder.path())?;
    Ok(Mac {
        engine,
        space,
        folder,
        hub,
    })
}

/// A phone's own empty author space.
fn phone_space() -> Failing<(tempfile::TempDir, Space)> {
    let folder = tempfile::tempdir()?;
    std::fs::write(
        folder.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    let space = Space::open(folder.path().to_string_lossy().into_owned())?;
    Ok((folder, space))
}

/// A Mac with the space open and a phone paired to it that has made its first copy.
async fn world() -> Failing<World> {
    let mac = the_mac()?;
    let me = new_device_identity(NAME.to_owned())?;
    let fingerprint = pair(&mac.hub, &me).await?;
    let (phone_folder, space) = phone_space()?;
    let link = MacLink {
        key_der: me.key_der,
        certificate_der: me.certificate_der,
        fingerprint,
        port: mac.hub.port().ok_or("no port")?,
        addresses: vec!["127.0.0.1".to_owned()],
        device_name: NAME.to_owned(),
    };
    let world = World {
        engine: mac.engine,
        mac_space: mac.space,
        _hub_folder: mac.folder,
        phone_folder,
        _hub: mac.hub,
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

async fn ask(world: &World, call: &Value) -> Failing<Value> {
    let reply = world
        .space
        .ai_ask(world.link.clone(), call.to_string(), false)
        .await?;
    Ok(serde_json::from_str(&reply)?)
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
    assert!(world.space.ai_flush(away).await.is_err());
    Ok(())
}

fn queue(world: &World) -> Failing<Value> {
    Ok(serde_json::from_str(&world.space.ai_queue()?)?)
}

fn done(reviewed: Reviewed) -> Failing<Value> {
    match reviewed {
        Reviewed::Done { json } => Ok(serde_json::from_str(&json)?),
        other => Err(format!("not done: {other:?}").into()),
    }
}

fn route<'a>(routes: &'a Value, task: &str) -> Failing<&'a Value> {
    routes
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["task"] == task))
        .ok_or_else(|| format!("no {task} in {routes}").into())
}

fn kept_models(world: &World) -> Failing<Value> {
    let kept = world
        .space
        .mac_models()?
        .ok_or("the phone keeps no models")?;
    Ok(serde_json::from_str(&kept)?)
}

// ---------------------------------------------------------------------------------------------------------------------
// «Qué modelo hace cada tarea»
// ---------------------------------------------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread")]
async fn the_models_are_read_from_the_mac_and_kept_on_the_phone_as_it_said_them() -> Tested {
    let _turn = TURNS.lock().await;
    let world = world().await?;
    assert!(world.space.mac_models()?.is_none(), "nothing heard yet");
    let reply = ask(&world, &json!({"type": "models", "id": "", "choice": null})).await?;
    assert_eq!(reply["type"], "models", "{reply}");
    // No Codex on this Mac: Claude is all the row offers, as the desktop's Ajustes would say.
    assert_eq!(
        route(&reply["routes"], "chat")?["offers"],
        json!(["claude"])
    );
    assert_eq!(kept_models(&world)?, reply["routes"]);
    let file = world.mac_space.path().join(".vivarium/agent/settings.json");
    assert!(!file.exists(), "a read writes nothing on the Mac");
    Ok(())
}

/// She chooses Opus and «Alto» for Cierre while the Mac is away: it waits, and the phone does not pretend it changed.
async fn choose_while_away(world: &World) -> Tested {
    let call = json!({"type": "models", "id": "", "choice": {"task": "close", "model": "opus", "effort": "high"}});
    let queued: Value =
        serde_json::from_str(&world.space.ai_enqueue(call.to_string(), String::new())?)?;
    assert_eq!(queued["kind"], "models");
    flush_while_away(world).await?;
    assert_eq!(queue(world)?[0]["state"], "waiting");
    assert!(world.space.mac_models()?.is_none(), "nothing is faked");
    Ok(())
}

/// The Mac keeps her choice when they meet, and the phone keeps what it answered.
async fn the_mac_keeps_the_choice(world: &World) -> Tested {
    let flushed = flush(world).await?;
    assert_eq!(flushed["sent"][0]["conversationId"], "models", "{flushed}");
    let routes: Value = serde_json::to_value(world.engine.agent_models(false)?)?;
    let close = route(&routes, "close")?;
    assert_eq!(close["chosen"]["model"], "opus", "the Mac keeps it");
    assert_eq!(close["chosen"]["effort"], "high");
    let kept = kept_models(world)?;
    assert_eq!(route(&kept, "close")?["chosen"], close["chosen"]);
    assert_eq!(world.space.ai_queue()?, "[]");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_model_chosen_while_the_mac_is_away_waits_and_is_kept_by_the_mac_when_they_meet() -> Tested
{
    let _turn = TURNS.lock().await;
    let world = world().await?;
    choose_while_away(&world).await?;
    the_mac_keeps_the_choice(&world).await
}

fn chosen_model<'a>(reply: &'a Value, task: &str) -> Failing<&'a Value> {
    Ok(&route(&reply["routes"], task)?["chosen"]["model"])
}

#[tokio::test(flavor = "multi_thread")]
async fn codex_is_refused_where_the_mac_has_none_and_a_repeated_choice_is_not_made_twice() -> Tested
{
    let _turn = TURNS.lock().await;
    let world = world().await?;
    let codex = json!({"type": "models", "id": "phone-codex", "choice": {"task": "consistency", "model": "codex", "effort": null}});
    let refused = ask(&world, &codex).await?;
    assert_eq!(refused["type"], "refused", "{refused}");
    let opus = json!({"type": "models", "id": "phone-1", "choice": {"task": "chat", "model": "opus", "effort": null}});
    assert_eq!(chosen_model(&ask(&world, &opus).await?, "chat")?, "opus");
    // She took it back on the Mac since; the same request, asked again after a lost answer, leaves her choice.
    world
        .engine
        .choose_agent_model(vivarium_engine::Task::Chat, None, None, false)?;
    assert!(chosen_model(&ask(&world, &opus).await?, "chat")?.is_null());
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------
// «Ortografía y norma»
// ---------------------------------------------------------------------------------------------------------------------

fn add_on_the_mac(world: &World, word: &str) -> Tested {
    world.engine.spelling_settings(Some(SpellingEdit::Add {
        word: word.to_owned(),
    }))?;
    Ok(())
}

fn change_on_the_phone(world: &World, edit: &Value) -> Failing<Value> {
    done(world.space.change_spelling(edit.to_string())?)
}

/// A word and a rule changed on the phone while the Mac is away: they count here at once and wait as one request.
async fn change_while_away(world: &World) -> Tested {
    let mine = change_on_the_phone(world, &json!({"kind": "add", "word": "Ciénaga"}))?;
    assert_eq!(mine["words"], json!(["Ciénaga"]));
    let rule = json!({"kind": "normRule", "rule": "dash", "enabled": false});
    change_on_the_phone(world, &rule)?;
    flush_while_away(world).await?;
    let waiting = queue(world)?;
    assert_eq!(waiting.as_array().map(Vec::len), Some(1), "{waiting}");
    assert_eq!(waiting[0]["kind"], "spelling");
    Ok(())
}

/// When they meet, the Mac keeps both words and the rule, and the phone keeps the Mac's answer.
async fn both_dictionaries_join(world: &World) -> Tested {
    let flushed = flush(world).await?;
    assert_eq!(
        flushed["sent"][0]["conversationId"], "spelling",
        "{flushed}"
    );
    let theirs = world.engine.spelling_settings(None)?;
    assert_eq!(theirs.words, ["Tidewater", "Ciénaga"], "the Mac keeps both");
    let phone = done(world.space.spelling_settings(None)?)?;
    assert_eq!(phone["words"], json!(["Tidewater", "Ciénaga"]));
    assert_eq!(phone["normDisabled"], json!(["dash"]));
    assert_eq!(world.space.ai_queue()?, "[]");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn her_dictionary_changed_on_the_phone_is_used_at_once_and_joins_the_macs_when_they_meet()
-> Tested {
    let _turn = TURNS.lock().await;
    let world = world().await?;
    add_on_the_mac(&world, "Tidewater")?;
    change_while_away(&world).await?;
    both_dictionaries_join(&world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_read_brings_the_macs_dictionary_with_what_still_waits_laid_over_it() -> Tested {
    let _turn = TURNS.lock().await;
    let world = world().await?;
    add_on_the_mac(&world, "Ondarreta")?;
    change_on_the_phone(&world, &json!({"kind": "add", "word": "Ciénaga"}))?;
    let reply = ask(&world, &json!({"type": "spelling", "id": "", "edits": []})).await?;
    assert_eq!(reply["settings"]["words"], json!(["Ondarreta"]), "{reply}");
    let phone = done(world.space.spelling_settings(None)?)?;
    assert_eq!(phone["words"], json!(["Ondarreta", "Ciénaga"]));
    assert_eq!(queue(&world)?[0]["state"], "waiting", "it still waits");
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------
// Apariencia, Letra y tamaño
// ---------------------------------------------------------------------------------------------------------------------

fn text_of(world: &World, next: Option<&Value>) -> Failing<Value> {
    let text = world.space.text_settings(next.map(Value::to_string))?;
    Ok(serde_json::from_str(&text)?)
}

/// The desktop's choices of theme, font and size, kept in the phone's own settings of the space.
fn choose_the_look(world: &World) -> Tested {
    assert_eq!(world.space.appearance(None)?, "\"system\"");
    assert_eq!(world.space.appearance(Some("dark".to_owned()))?, "\"dark\"");
    assert!(world.space.appearance(Some("sepia".to_owned())).is_err());
    let before = json!({"font": "literata", "width": "medium", "size": 18});
    assert_eq!(text_of(world, None)?, before);
    let next = json!({"font": "georgia", "width": "medium", "size": 20});
    assert_eq!(text_of(world, Some(&next))?, next);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn the_look_is_kept_in_the_phones_own_settings_with_the_desktops_choices() -> Tested {
    let _turn = TURNS.lock().await;
    let world = world().await?;
    choose_the_look(&world)?;
    let saved = std::fs::read_to_string(world.phone_folder.path().join(".vivarium/space.json"))?;
    assert!(saved.contains("\"dark\""), "{saved}");
    assert!(saved.contains("georgia"), "{saved}");
    // Each device keeps its own: the sync does not carry it, and the Mac's stays as it was.
    sync(&world).await?;
    assert_eq!(
        serde_json::to_value(world.engine.appearance(None)?)?,
        "system"
    );
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------
// «Añadir parte»
// ---------------------------------------------------------------------------------------------------------------------

fn is_chapter_eight(node: &Value) -> bool {
    let id = node["id"].as_str().unwrap_or_default();
    id.contains("ch-08-nora") && node["container"] == true
}

fn tree_nodes(world: &World) -> Failing<Vec<Value>> {
    let tree: Value = serde_json::from_str(&world.space.work_tree(WORK.to_owned())?)?;
    Ok(tree["nodes"].as_array().cloned().unwrap_or_default())
}

fn chapter_eight(world: &World) -> Failing<String> {
    let nodes = tree_nodes(world)?;
    let found = nodes.iter().find(|node| is_chapter_eight(node));
    let id = found.and_then(|node| node["id"].as_str());
    Ok(id.ok_or("no chapter 8")?.to_owned())
}

/// «Añadir parte» in chapter 8, as the desktop's column does: a part of the outline's unit type, saved on the phone.
fn add_a_part(world: &World) -> Failing<String> {
    let parent = chapter_eight(world)?;
    let added = world
        .space
        .add_branch(WORK.to_owned(), Some(parent), Some("part".to_owned()))?;
    let added: Value = serde_json::from_str(&added)?;
    let id = added["id"].as_str().ok_or("no id")?.to_owned();
    assert!(
        id.starts_with("branches/ep4-the-storm/ch-08-nora/"),
        "{added}"
    );
    let listed = tree_nodes(world)?
        .iter()
        .any(|node| node["id"] == id.as_str());
    assert!(listed, "the tree lists it");
    Ok(id)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_part_added_on_the_phone_is_saved_there_and_recorded_on_the_mac_by_the_next_sync()
-> Tested {
    let _turn = TURNS.lock().await;
    let world = world().await?;
    let file = Path::new(WORK).join(add_a_part(&world)?);
    let bytes = std::fs::read(world.phone_folder.path().join(&file))?;
    assert!(String::from_utf8(bytes.clone())?.contains("x-vivarium-level: part"));
    let mac_file = world.mac_space.path().join(&file);
    assert!(!mac_file.exists(), "not on the Mac before the sync");
    sync(&world).await?;
    assert_eq!(std::fs::read(&mac_file)?, bytes, "byte for byte");
    let recorded = git(
        world.mac_space.path(),
        &["log", "--name-only", "--format=%s"],
    )?;
    assert!(recorded.contains(&*file.to_string_lossy()), "{recorded}");
    assert_eq!(git(world.mac_space.path(), &["status", "--porcelain"])?, "");
    Ok(())
}
