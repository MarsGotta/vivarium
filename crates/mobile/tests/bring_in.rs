//! Bringing a folder in from the phone, with the Mac doing it: a real Mac (the engine's hub with an engine behind it) and a real
//! phone (the bridge's functions), over real sockets, with the repo's fake Claude Code (`tests/whole/support/fake-claude.mjs`, no
//! model and no login) proposing the groups. The folder is invented: the fixture "legacy-tidewater-space". The phone copies it,
//! reads its inventory without writing, the sync carries it, the Mac proposes, the phone decides each group and applies, and the
//! result comes back by a sync; while the Mac is away the copy stays and the phone still reads it.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Value, json};
use vivarium_engine::{Agents, Engine, Hub, HubConfig, PairingPayload};
use vivarium_mobile::{
    DeviceIdentity, LinkError, MacLink, Space, confirmation_digits, new_device_identity,
    pair_with_mac,
};

type Tested = Result<(), Box<dyn std::error::Error>>;

const NAME: &str = "iPhone de prueba";
/// Only a guard against a hang: what is waited for comes long before, also with the machine busy.
const HUNG: Duration = Duration::from_secs(120);
const FOLDER: &str = "tidewater";
/// What the fake agent quotes of the bible for the relationship it proposes.
const QUOTE: &str = "Comparten un barco desde los quince y nunca han hablado de quién lo paga.";

/// The fake Claude Code is one folder on the test process's PATH, so the tests that use it take turns.
static TURNS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static FAKE: OnceLock<PathBuf> = OnceLock::new();

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn legacy() -> PathBuf {
    repo().join("fixtures/legacy-tidewater-space")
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
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fake-claude-bring-in");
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

/// The fake reads the folder through the bring-in's tools and proposes the fixture's relationships and secret.
fn configure_migration(fake: &Path) -> Tested {
    let config =
        json!({ "state": "connected", "review": "migration", "otherComment": null, "BRANCH": "" });
    std::fs::write(fake.join("config.json"), config.to_string())?;
    let _ = std::fs::remove_file(fake.join("finish"));
    Ok(())
}

/// The Mac's space: the fixture without the folder to bring in, which only the phone has, in git.
fn mac_space() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    let space = tempfile::tempdir()?;
    copy(&legacy(), space.path())?;
    std::fs::remove_dir_all(space.path().join(FOLDER))?;
    run(
        "git",
        &["init", "--quiet", "--initial-branch=main"],
        space.path(),
    )?;
    run("git", &["add", "-A"], space.path())?;
    let commit = [
        "-c",
        "user.name=Autora",
        "-c",
        "user.email=a@example.test",
        "commit",
        "--quiet",
        "-m",
        "Primera",
    ];
    run("git", &commit, space.path())?;
    Ok(space)
}

struct World {
    _mac_space: tempfile::TempDir,
    _hub_folder: tempfile::TempDir,
    _phone_folder: tempfile::TempDir,
    picked: tempfile::TempDir,
    hub: Hub,
    space: Space,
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
    let (key, certificate) = (me.key_der.clone(), me.certificate_der.clone());
    let (linked, ()) = tokio::join!(
        pair_with_mac(key, certificate, code, NAME.to_owned()),
        author
    );
    Ok(linked?.fingerprint)
}

/// Vivarium opened on the Mac: a new engine on the space, and the hub with what it keeps in its own folder.
fn open_mac(mac_space: &Path, hub_folder: &Path) -> Result<Hub, Box<dyn std::error::Error>> {
    let (events, _events) = std::sync::mpsc::channel();
    let engine = Engine::start(events, || "2026-12-21T10:00:00Z".to_owned())?;
    engine.open_space(mac_space);
    let home = std::env::var("HOME")?;
    engine.set_cache_dir(&Path::new(&home).join("Library/Caches/vivarium-mobile-bring-in-test"));
    Ok(Hub::open(HubConfig {
        folder: hub_folder.join("hub"),
        name: "Mac de prueba".to_owned(),
        agents: Arc::new(|| Agents {
            claude: true,
            codex: false,
        }),
        clock: Arc::new(SystemTime::now),
        on_change: Arc::new(|| {}),
        host: Some(Arc::new(engine)),
    })?)
}

/// A phone's own author space, empty.
fn phone_space() -> Result<(tempfile::TempDir, Space), Box<dyn std::error::Error>> {
    let folder = tempfile::tempdir()?;
    let marker = "vivarium: 1\nkind: author-space\n";
    std::fs::write(folder.path().join("vivarium.yml"), marker)?;
    let space = Space::open(folder.path().to_string_lossy().into_owned())?;
    Ok((folder, space))
}

/// The invented folder the author picks in Files, outside both spaces.
fn picked_folder() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    let picked = tempfile::tempdir()?;
    copy(&legacy().join(FOLDER), &picked.path().join(FOLDER))?;
    Ok(picked)
}

/// A Mac paired with a phone that made its first copy, and an invented folder picked in Files.
async fn world() -> Result<World, Box<dyn std::error::Error>> {
    let (mac_space, hub_folder) = (mac_space()?, tempfile::tempdir()?);
    let hub = open_mac(mac_space.path(), hub_folder.path())?;
    let me = new_device_identity(NAME.to_owned())?;
    let fingerprint = pair(&hub, &me).await?;
    let (phone_folder, space) = phone_space()?;
    let link = link_of(&me, &fingerprint, hub.port().ok_or("no port")?);
    let world = World {
        _mac_space: mac_space,
        _hub_folder: hub_folder,
        _phone_folder: phone_folder,
        picked: picked_folder()?,
        hub,
        space,
        link,
    };
    world.sync().await?;
    Ok(world)
}

impl World {
    /// The author quits Vivarium on the Mac and opens it again.
    fn mac_opened_again(self) -> Result<Self, Box<dyn std::error::Error>> {
        drop(self.hub);
        let hub = open_mac(self._mac_space.path(), self._hub_folder.path())?;
        let mut link = self.link;
        link.port = hub.port().ok_or("no port")?;
        Ok(Self { hub, link, ..self })
    }

    async fn sync(&self) -> Tested {
        let link = self.link.clone();
        let (key, certificate) = (link.key_der, link.certificate_der);
        self.space
            .sync_with_mac(
                key,
                certificate,
                link.fingerprint,
                link.port,
                link.addresses,
                link.device_name,
            )
            .await?;
        Ok(())
    }

    async fn copy_in(&self) -> Result<Value, Box<dyn std::error::Error>> {
        let source = self
            .picked
            .path()
            .join(FOLDER)
            .to_string_lossy()
            .into_owned();
        let copied = self
            .space
            .bring_in_copy(source, "iCloud Drive › tidewater".to_owned())
            .await?;
        Ok(serde_json::from_str(&copied)?)
    }

    async fn ask(
        &self,
        call: Value,
        sync_first: bool,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        let reply = self
            .space
            .bring_in_ask(self.link.clone(), call.to_string(), sync_first)
            .await?;
        Ok(serde_json::from_str(&reply)?)
    }

    async fn view(&self) -> Result<Value, Box<dyn std::error::Error>> {
        let reply = self
            .ask(json!({ "type": "view", "folder": FOLDER }), false)
            .await?;
        assert_eq!(reply["type"], "view", "{reply}");
        Ok(reply)
    }

    /// Asks the Mac's view until `enough` says what it came for, as the screen does while the Mac works.
    async fn until(
        &self,
        enough: impl Fn(&Value) -> bool,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        let hung = Instant::now() + HUNG;
        while Instant::now() < hung {
            let reply = self.view().await?;
            if enough(&reply) {
                return Ok(reply);
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        Err("the Mac never got there".into())
    }

    async fn decide(&self, call: Value) -> Result<Value, Box<dyn std::error::Error>> {
        let reply = self.ask(call, false).await?;
        assert_eq!(reply["type"], "view", "{reply}");
        Ok(reply)
    }
}

/// Keeps a payload the phone was given for the Jest tests of the screen, when `VIVARIUM_PAYLOADS_OUT` names a folder.
fn keep(name: &str, payload: &Value) {
    if let Some(folder) = std::env::var_os("VIVARIUM_PAYLOADS_OUT") {
        let _ = std::fs::write(Path::new(&folder).join(name), payload.to_string());
    }
}

/// The relationship the AI proposed, as the Mac's view gives it to the phone.
fn proposed_relationship(view: &Value) -> Option<&Value> {
    view["migration"]["groups"]
        .as_array()?
        .iter()
        .find(|group| group["kind"] == "relationships")?["items"]
        .as_array()?
        .iter()
        .find(|item| item["name"] == "Nora e Iris")
}

/// The phone decides the file that cannot be read and every group, each answered with the Mac's view after it.
async fn decide_everything(world: &World) -> Tested {
    let file = json!({ "type": "file", "folder": FOLDER, "path": "bible/13-chronology.docx", "decision": "archive" });
    world.decide(file).await?;
    for kind in ["characters", "relationships", "secrets", "branches"] {
        let group =
            json!({ "type": "group", "folder": FOLDER, "kind": kind, "decision": "accepted" });
        let view = world.decide(group).await?;
        let groups = view["migration"]["groups"].as_array().ok_or("no groups")?;
        assert!(
            groups
                .iter()
                .any(|group| group["kind"] == kind && group["decision"] == "accepted")
        );
        keep("bring-in-decided.json", &view);
    }
    Ok(())
}

/// The copy, its inventory read on the phone, and the proposal asked of the Mac's AI, once.
async fn copied_and_proposed(world: &World) -> Result<Value, Box<dyn std::error::Error>> {
    let copied = world.copy_in().await?;
    assert_eq!(
        (copied["folder"].as_str(), copied["copied"].as_u64()),
        (Some(FOLDER), Some(12))
    );
    let local: Value = serde_json::from_str(&world.space.bring_in_view(FOLDER.to_owned())?)?;
    assert_eq!(local["inventory"]["bible"], 5);
    assert_eq!(local["groups"], json!([]));
    keep("bring-in-local.json", &local);
    let propose = json!({ "type": "propose", "id": "phone-1", "folder": FOLDER });
    assert_eq!(
        world.ask(propose.clone(), true).await?,
        json!({ "type": "started", "repeated": false })
    );
    assert_eq!(
        world.ask(propose, false).await?["repeated"],
        true,
        "the same request runs once"
    );
    let proposed = world
        .until(|view| {
            view["asking"]["running"] == false && view["migration"]["stage"] == "proposal"
        })
        .await?;
    keep("bring-in-proposal.json", &proposed);
    Ok(proposed)
}

/// What the AI proposed reaches the phone with its exact text, for her to accept or discard.
fn assert_the_exact_text(proposed: &Value) -> Tested {
    assert_eq!(proposed["asking"]["ended"], "done");
    let item = proposed_relationship(proposed).ok_or("no relationship")?;
    let fields = item["fields"].as_array().ok_or("no fields")?;
    let quoted = |field: &Value| field["kind"] == "fromBible" && field["value"] == QUOTE;
    assert!(fields.iter().any(quoted), "{item}");
    Ok(())
}

/// Applies on the Mac and waits until the conversion ends there.
async fn applied(world: &World) -> Tested {
    let apply = json!({ "type": "apply", "folder": FOLDER });
    let applied = world.ask(apply, false).await?;
    assert_eq!(applied, json!({ "type": "applied", "problem": null }));
    tokio::time::sleep(Duration::from_millis(300)).await;
    let done = world
        .until(|view| view["migration"]["stage"] == "done")
        .await?;
    keep("bring-in-done.json", &done);
    Ok(())
}

/// The phone converted nothing: the work reaches it by the sync.
async fn assert_it_came_back_by_a_sync(world: &World) -> Tested {
    assert!(world.space.works()?.iter().all(|work| work.id != FOLDER));
    world.sync().await?;
    let works = world.space.works()?;
    assert!(works.iter().any(|work| work.id == FOLDER), "{works:?}");
    let archived = world
        ._phone_folder
        .path()
        .join("tidewater/archive/bible/04-nora-vance.md");
    assert!(archived.is_file());
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn the_phone_brings_a_folder_in_and_the_mac_does_it() -> Tested {
    let _turn = TURNS.lock().await;
    configure_migration(fake_claude()?)?;
    let world = world().await?;
    assert_the_exact_text(&copied_and_proposed(&world).await?)?;
    decide_everything(&world).await?;
    applied(&world).await?;
    assert_it_came_back_by_a_sync(&world).await?;
    drop(world.hub);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn while_the_mac_is_away_the_copy_stays_and_is_read_on_the_phone() -> Tested {
    let world = world().await?;
    world.copy_in().await?;
    let World {
        hub,
        space,
        link,
        _phone_folder: folder,
        ..
    } = world;
    drop(hub);
    let call = json!({ "type": "view", "folder": FOLDER }).to_string();
    let away = space.bring_in_ask(link, call, true).await;
    assert!(matches!(away, Err(LinkError::Unreachable)), "{away:?}");
    let local: Value = serde_json::from_str(&space.bring_in_view(FOLDER.to_owned())?)?;
    assert_eq!(local["stage"], "ready");
    assert_eq!(local["inventory"]["manuscript"], 3);
    assert!(
        folder
            .path()
            .join("tidewater/bible/04-nora-vance.md")
            .is_file()
    );
    let offers: Value = serde_json::from_str(&space.bring_in_offers()?)?;
    assert_eq!(offers[0]["folder"], FOLDER);
    let from: Value = serde_json::from_str(&space.brought_from()?)?;
    assert_eq!(from[FOLDER], "iCloud Drive › tidewater");
    Ok(())
}

/// The answer to «Proponer» was lost and the Mac quit since: the same request, asked again, does not run the AI a second time.
#[tokio::test(flavor = "multi_thread")]
async fn a_proposal_the_mac_was_asked_for_is_not_run_again_after_it_quits() -> Tested {
    let _turn = TURNS.lock().await;
    configure_migration(fake_claude()?)?;
    let world = world().await?;
    copied_and_proposed(&world).await?;
    let world = world.mac_opened_again()?;
    let propose = json!({ "type": "propose", "id": "phone-1", "folder": FOLDER });
    let again = world.ask(propose, true).await?;
    assert_eq!(again["type"], "started", "{again}");
    assert_eq!(again["repeated"], true, "{again}");
    let view = world.view().await?;
    assert_eq!(view["migration"]["stage"], "proposal");
    assert_eq!(view["asking"]["running"], false, "{view}");
    Ok(())
}
