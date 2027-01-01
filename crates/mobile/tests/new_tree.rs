//! A new tree started on the phone, tried against a real Mac (the engine's hub with an engine behind it) and a real phone (the
//! bridge's functions), over real sockets, with the repo's fake Claude Code (`tests/whole/support/fake-claude.mjs`, no model and no
//! login). A turn is answered by the Mac's own `discuss_tree` and taken into the phone's conversation while nothing is written on the
//! Mac; turns asked while the Mac is away wait and go in order; and the tree created on the phone reaches the Mac with its files at
//! the next sync, where the Mac records it, with the roots she accepted and discarded in its own decision log, once.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};
use vivarium_engine::{Agents, Engine, Hub, HubConfig, PairingPayload, SpaceStatus};
use vivarium_mobile::{
    DeviceIdentity, MacLink, Space, confirmation_digits, new_device_identity, pair_with_mac,
};

type Tested = Result<(), Box<dyn std::error::Error>>;

const NAME: &str = "iPhone de prueba";
const IDEA: &str = "Una farera se queda en el faro.";

/// The fake Claude Code is one folder on the test process's PATH, so the tests that use it take turns.
static TURNS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static FAKE: OnceLock<PathBuf> = OnceLock::new();

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn git(root: &Path, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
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
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// Writes the fake's files into `folder` and returns the login shell.
fn write_fake(folder: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let node = Command::new("sh")
        .args(["-c", "command -v node"])
        .output()?
        .stdout;
    let script = std::fs::read_to_string(repo().join("tests/whole/support/fake-claude.mjs"))?;
    let program = folder.join("claude");
    std::fs::write(
        &program,
        format!("#!{}\n{script}", String::from_utf8(node)?.trim()),
    )?;
    std::fs::write(folder.join("package.json"), r#"{"type":"module"}"#)?;
    let shell = folder.join("login-shell");
    let login = "#!/bin/sh\n[ \"$1\" = -ilc ] && printf \"\\000%s\\000\" \"${0%/*}\"\n";
    std::fs::write(&shell, login)?;
    Command::new("chmod")
        .args(["700", &program.to_string_lossy(), &shell.to_string_lossy()])
        .status()?;
    std::os::unix::fs::symlink("/usr/bin/git", folder.join("git"))?;
    let config =
        json!({ "state": "connected", "review": "new-tree", "ACCOUNT": "author@example.test" });
    std::fs::write(folder.join("config.json"), config.to_string())?;
    Ok(shell)
}

/// A folder holding a `claude` that speaks the CLI protocol, a login shell that reports it as the PATH, and git.
fn fake_claude() -> Result<&'static Path, Box<dyn std::error::Error>> {
    if let Some(folder) = FAKE.get() {
        return Ok(folder);
    }
    // It outlives every test of this binary, so it is in Cargo's folder for them and each run makes it anew.
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fake-claude-new-tree");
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

/// The Mac's space: a work with one part, kept in git.
fn mac_space() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    let space = tempfile::tempdir()?;
    for (relative, text) in [
        ("vivarium.yml", "vivarium: 1\nkind: author-space\n"),
        (
            "mareas/index.md",
            "---\nokf_version: \"0.3\"\ntitle: Mareas\n---\n",
        ),
        (
            "mareas/branches/part-1.md",
            "---\ntype: Branch\nx-vivarium-level: part\n---\n\nUna frase.\n",
        ),
    ] {
        let file = space.path().join(relative);
        std::fs::create_dir_all(file.parent().ok_or("no folder")?)?;
        std::fs::write(file, text)?;
    }
    git(space.path(), &["init", "--quiet", "--initial-branch=main"])?;
    git(space.path(), &["add", "-A"])?;
    git(space.path(), &["commit", "--quiet", "-m", "Primera"])?;
    Ok(space)
}

struct World {
    mac: Engine,
    mac_space: tempfile::TempDir,
    _hub_folder: tempfile::TempDir,
    _phone_folder: tempfile::TempDir,
    phone_root: PathBuf,
    hub: Hub,
    space: Space,
    link: MacLink,
}

/// Pairs the phone `me` with the hub, the author confirming the digits on the Mac, and says the Mac's fingerprint.
async fn pair(hub: &Hub, me: &DeviceIdentity) -> Result<String, Box<dyn std::error::Error>> {
    hub.open_pairing()?;
    let mut payload: PairingPayload =
        serde_json::from_str(&hub.view().offer.ok_or("no window")?.payload)?;
    payload.addresses = vec!["127.0.0.1".to_owned()];
    payload.tailscale = Vec::new();
    let code = payload.encode()?;
    let digits = confirmation_digits(me.certificate_der.clone(), code.clone())?;
    let author = async {
        let hung = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while std::time::Instant::now() < hung {
            if hub.view().confirm.is_some_and(|asked| asked.code == digits) {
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

fn open_hub(folder: &Path, engine: &Engine) -> Result<Hub, Box<dyn std::error::Error>> {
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

/// The Mac: its space open in an engine, and the hub that listens.
fn start_mac()
-> Result<(tempfile::TempDir, Engine, tempfile::TempDir, Hub), Box<dyn std::error::Error>> {
    let mac_space = mac_space()?;
    let (events, _events) = std::sync::mpsc::channel();
    let mac = Engine::start(events, || "2026-12-21T10:00:00Z".to_owned())?;
    mac.open_space(mac_space.path());
    let hub_folder = tempfile::tempdir()?;
    let hub = open_hub(hub_folder.path(), &mac)?;
    Ok((mac_space, mac, hub_folder, hub))
}

/// The phone's own author space, with no works.
fn open_phone() -> Result<(tempfile::TempDir, PathBuf, Space), Box<dyn std::error::Error>> {
    let folder = tempfile::tempdir()?;
    let root = folder.path().join("space");
    std::fs::create_dir(&root)?;
    std::fs::write(
        root.join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    let space = Space::open(root.to_string_lossy().into_owned())?;
    Ok((folder, root, space))
}

/// A Mac with its space open and a phone with a space of its own, paired, that has made its first copy.
async fn world() -> Result<World, Box<dyn std::error::Error>> {
    let (mac_space, mac, hub_folder, hub) = start_mac()?;
    let me = new_device_identity(NAME.to_owned())?;
    let fingerprint = pair(&hub, &me).await?;
    let (phone_folder, phone_root, space) = open_phone()?;
    let link = MacLink {
        key_der: me.key_der,
        certificate_der: me.certificate_der,
        fingerprint,
        port: hub.port().ok_or("no port")?,
        addresses: vec!["127.0.0.1".to_owned()],
        device_name: NAME.to_owned(),
    };
    let world = World {
        mac,
        mac_space,
        _hub_folder: hub_folder,
        _phone_folder: phone_folder,
        phone_root,
        hub,
        space,
        link,
    };
    world.sync().await?;
    Ok(world)
}

impl World {
    async fn sync(&self) -> Result<Value, Box<dyn std::error::Error>> {
        let link = MacLink {
            port: self.hub.port().unwrap_or(self.link.port),
            ..self.link.clone()
        };
        self.sync_with(link).await
    }

    async fn sync_with(&self, link: MacLink) -> Result<Value, Box<dyn std::error::Error>> {
        let report = self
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
        Ok(serde_json::from_str(&report)?)
    }

    async fn flush(&self, link: &MacLink) -> Result<Value, Box<dyn std::error::Error>> {
        Ok(serde_json::from_str(
            &self.space.ai_flush(link.clone()).await?,
        )?)
    }

    fn drafts(&self) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
        let options: Value = serde_json::from_str(&self.space.new_tree_options()?)?;
        Ok(options["drafts"].as_array().cloned().unwrap_or_default())
    }

    fn queue(&self) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
        Ok(serde_json::from_str(&self.space.ai_queue()?)?)
    }
}

/// A new conversation with its name, kit and form chosen, as the screen saves it before the first turn.
fn new_draft(world: &World) -> Result<Value, Box<dyn std::error::Error>> {
    let options: Value = serde_json::from_str(&world.space.new_tree_options()?)?;
    let draft = json!({
        "id": options["newDraftId"],
        "details": { "name": "Las noches largas", "kitId": "long-form-narrative", "form": "serial" },
        "zeed": { "premise": "", "centralProblem": "", "intention": "" },
        "turns": [], "authored": [], "roots": [],
    });
    world.space.save_tree_draft(draft.to_string())?;
    Ok(draft)
}

fn turn_call(draft: &Value, question: &str) -> String {
    json!({ "type": "discussTree", "id": "", "draft": draft, "question": question }).to_string()
}

/// Files by path inside a space, with their bytes.
type Files = Vec<(String, Vec<u8>)>;

/// Every file of a space but its hidden folders, with its bytes.
fn files(root: &Path) -> Result<Files, Box<dyn std::error::Error>> {
    let mut found = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder)? {
            let entry = entry?;
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            if entry.file_type()?.is_dir() {
                folders.push(entry.path());
            } else {
                let path = entry
                    .path()
                    .strip_prefix(root)?
                    .to_string_lossy()
                    .into_owned();
                found.push((path, std::fs::read(entry.path())?));
            }
        }
    }
    found.sort();
    Ok(found)
}

/// The reply of the fake Claude, taken into the phone's conversation as the desktop's screen takes it.
fn assert_the_reply_was_taken(world: &World) -> Tested {
    let saved = &world.drafts()?[0];
    let turn = &saved["turns"][0];
    assert_eq!(
        (turn["question"].as_str(), turn["answer"].as_str()),
        (Some(IDEA), Some("¿Qué está dispuesta a dejar la nieta?"))
    );
    assert_eq!(turn["changed"], json!(["premise", "centralProblem"]));
    assert_eq!(turn["rootsProposed"], 2);
    assert_eq!(
        saved["zeed"]["premise"],
        "Una farera se niega a dejar el faro automatizado."
    );
    let roots: Vec<_> = saved["roots"]
        .as_array()
        .ok_or("no roots")?
        .iter()
        .map(|card| (card["idea"]["name"].clone(), card["decision"].clone()))
        .collect();
    assert_eq!(
        roots,
        [
            (json!("La abuela"), json!("pending")),
            (json!("La nieta"), json!("pending"))
        ]
    );
    Ok(())
}

/// What the Mac holds: its files, its history and its working tree.
fn mac_state(world: &World) -> Result<(Files, String, String), Box<dyn std::error::Error>> {
    let root = world.mac_space.path();
    Ok((
        files(root)?,
        git(root, &["rev-parse", "HEAD"])?,
        // Every run leaves its line in the journal, which is not hers: see `journalled`.
        git(
            root,
            &["status", "--porcelain", "--", ".", ":(exclude).vivarium"],
        )?,
    ))
}

/// Her files and their history are as they were, and the journal says who took the turn.
fn assert_only_journalled(world: &World, before: &(Files, String, String)) -> Tested {
    assert_eq!(&mac_state(world)?, before, "the Mac wrote nothing");
    assert!(journalled(world.mac_space.path())?.contains("· new tree\n"));
    Ok(())
}

/// What the space's journal holds.
fn journalled(root: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let mut text = String::new();
    for entry in std::fs::read_dir(root.join(".vivarium/agent/journal"))? {
        text.push_str(&std::fs::read_to_string(entry?.path())?);
    }
    Ok(text)
}

/// Keeps her idea for the Mac, as the screen does when she sends it.
fn ask(world: &World, draft: &Value) -> Tested {
    let queued: Value = serde_json::from_str(
        &world
            .space
            .ai_enqueue(turn_call(draft, IDEA), String::new())?,
    )?;
    assert_eq!(
        (queued["kind"].as_str(), queued["text"].as_str()),
        (Some("tree"), Some(IDEA))
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_turn_asked_on_the_phone_is_answered_by_the_mac_and_written_nowhere_but_the_conversation()
-> Tested {
    let _turn = TURNS.lock().await;
    fake_claude()?;
    let world = world().await?;
    let draft = new_draft(&world)?;
    let before = mac_state(&world)?;
    ask(&world, &draft)?;
    let flushed = world.flush(&world.link).await?;
    assert_eq!(
        flushed["sent"][0]["conversationId"], draft["id"],
        "{flushed}"
    );
    assert!(
        world.queue()?.is_empty(),
        "the turn left the queue once the Mac answered it"
    );
    assert_the_reply_was_taken(&world)?;
    assert_only_journalled(&world, &before)
}

/// No Mac answers: both turns wait, and the conversation holds none of them yet.
async fn assert_they_wait_while_the_mac_is_away(world: &World) -> Tested {
    let away = MacLink {
        port: 9,
        ..world.link.clone()
    };
    assert!(
        world.space.ai_flush(away).await.is_err(),
        "no Mac answers there"
    );
    let waiting: Vec<_> = world
        .queue()?
        .iter()
        .map(|item| (item["kind"].clone(), item["state"].clone()))
        .collect();
    assert_eq!(waiting, vec![(json!("tree"), json!("waiting")); 2]);
    assert!(
        world.drafts()?[0]["turns"]
            .as_array()
            .is_some_and(Vec::is_empty)
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn turns_asked_while_the_mac_is_away_wait_and_go_in_order_each_with_the_replies_before_it()
-> Tested {
    let _turn = TURNS.lock().await;
    fake_claude()?;
    let world = world().await?;
    let draft = new_draft(&world)?;
    world
        .space
        .ai_enqueue(turn_call(&draft, IDEA), String::new())?;
    world.space.ai_enqueue(
        turn_call(&draft, "Solo una raíz más: el faro."),
        String::new(),
    )?;
    assert_they_wait_while_the_mac_is_away(&world).await?;
    let flushed = world.flush(&world.link).await?;
    assert_eq!(
        flushed["sent"].as_array().map(Vec::len),
        Some(2),
        "{flushed}"
    );
    let turns = world.drafts()?[0]["turns"].clone();
    // The second turn reached the Mac with the first one's reply: the fake answers it only when the idea is in the conversation.
    assert_eq!(turns[1]["answer"], "¿Cómo es el faro?");
    assert_eq!(
        (
            turns[0]["rootsProposed"].clone(),
            turns[1]["rootsProposed"].clone()
        ),
        (json!(2), json!(1))
    );
    assert!(world.queue()?.is_empty());
    Ok(())
}

/// The conversation of a tree she is about to create: a Zeed, one root accepted and one discarded.
fn decided(world: &World) -> Result<Value, Box<dyn std::error::Error>> {
    let mut draft = new_draft(world)?;
    draft["zeed"]["premise"] = json!("Una farera se niega a dejar el faro.");
    draft["authored"] = json!(["premise"]);
    draft["roots"] = json!([
        { "idea": { "typeId": "Character", "name": "La abuela", "description": "Farera jubilada." }, "decision": "accepted" },
        { "idea": { "typeId": "Place", "name": "El faro", "description": "Automatizado." }, "decision": "discarded" },
    ]);
    world.space.save_tree_draft(draft.to_string())?;
    // A turn that still waits for the Mac has nowhere to go once the tree is made.
    world
        .space
        .ai_enqueue(turn_call(&draft, IDEA), String::new())?;
    Ok(draft)
}

fn assert_the_phone_wrote_the_tree(world: &World, created: &Value) -> Tested {
    let works = created["library"]["works"].as_array().ok_or("no works")?;
    assert!(
        works.iter().any(|work| work["id"] == "las-noches-largas"),
        "{created}"
    );
    let tree = world.phone_root.join("las-noches-largas");
    for file in [
        "index.md",
        "zeed.md",
        "outline.md",
        "tone.md",
        "where-we-are.md",
        "roots/characters/la-abuela.md",
    ] {
        assert!(tree.join(file).is_file(), "{file} was written");
    }
    assert!(
        !tree.join("roots/places/el-faro.md").exists(),
        "a discarded root has no file"
    );
    assert!(
        std::fs::read_to_string(tree.join("zeed.md"))?
            .contains("Una farera se niega a dejar el faro.")
    );
    assert!(
        world.drafts()?.is_empty() && world.queue()?.is_empty(),
        "the conversation and its waiting turn are gone"
    );
    Ok(())
}

/// The files of the new tree, by path, on one side.
fn tree_files(root: &Path) -> Result<Files, Box<dyn std::error::Error>> {
    Ok(files(root)?
        .into_iter()
        .filter(|(path, _)| path.starts_with("las-noches-largas/"))
        .collect())
}

/// Every file reached the Mac byte for byte, the Mac recorded them in its history, and its library lists the tree.
fn assert_the_mac_recorded_the_tree(world: &World) -> Tested {
    let mac = world.mac_space.path();
    assert_eq!(tree_files(mac)?, tree_files(&world.phone_root)?);
    let recorded = git(
        mac,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            "HEAD",
            "--",
            "las-noches-largas",
        ],
    )?;
    assert!(recorded.contains("las-noches-largas/zeed.md"), "{recorded}");
    assert!(
        recorded.contains("las-noches-largas/roots/characters/la-abuela.md"),
        "{recorded}"
    );
    assert_eq!(
        git(mac, &["status", "--porcelain"])?,
        "",
        "the Mac recorded all of it"
    );
    let SpaceStatus::Space { works, .. } = world.mac.space_status() else {
        return Err("the Mac has no space".into());
    };
    assert!(
        works
            .iter()
            .any(|work| work.id == "las-noches-largas" && work.title == "Las noches largas")
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tree_created_on_the_phone_reaches_the_mac_with_its_files_and_the_mac_records_it()
-> Tested {
    let _turn = TURNS.lock().await;
    let world = world().await?;
    let created: Value =
        serde_json::from_str(&world.space.create_tree(decided(&world)?.to_string())?)?;
    assert_the_phone_wrote_the_tree(&world, &created)?;
    let report = world.sync().await?;
    assert!(
        report["taken"].as_u64().is_some_and(|taken| taken >= 6),
        "{report}"
    );
    assert_eq!(report["recorded"], 1, "{report}");
    assert_the_mac_recorded_the_tree(&world)?;
    assert_the_mac_holds_her_decisions(&world)
}

/// The work's decision log on the Mac and on the phone.
fn logs(world: &World) -> Result<(Vec<u8>, Vec<u8>), Box<dyn std::error::Error>> {
    let log = "las-noches-largas/.vivarium/decisions.jsonl";
    Ok((
        std::fs::read(world.mac_space.path().join(log))?,
        std::fs::read(world.phone_root.join(log))?,
    ))
}

/// The roots she accepted and discarded are in the Mac's record as the phone's own record tells them, in their order, and the Mac's
/// history holds them.
fn assert_the_mac_holds_her_decisions(world: &World) -> Tested {
    let (mac, phone) = logs(world)?;
    assert_eq!(mac, phone);
    let text = String::from_utf8(mac)?;
    let told: Vec<(Value, Value)> = text
        .lines()
        .map(|line| {
            serde_json::from_str::<Value>(line).map(|v| (v["kind"].clone(), v["name"].clone()))
        })
        .collect::<Result<_, _>>()?;
    assert_eq!(
        told,
        [
            (json!("acceptNewRoot"), json!("La abuela")),
            (json!("discardNewRoot"), json!("El faro"))
        ]
    );
    let held = git(
        world.mac_space.path(),
        &["show", "HEAD:las-noches-largas/.vivarium/decisions.jsonl"],
    )?;
    assert_eq!(held, text.trim_end());
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn what_she_decided_in_a_tree_made_away_from_the_mac_reaches_its_record_at_the_next_sync_once()
-> Tested {
    let _turn = TURNS.lock().await;
    let world = world().await?;
    world.space.create_tree(decided(&world)?.to_string())?;
    let away = MacLink {
        port: 9,
        ..world.link.clone()
    };
    assert!(world.sync_with(away).await.is_err(), "no Mac answers there");
    assert!(!world.mac_space.path().join("las-noches-largas").exists());
    assert_eq!(world.sync().await?["recorded"], 1);
    assert_the_mac_holds_her_decisions(&world)?;
    let (once, _) = logs(&world)?;
    assert_eq!(world.sync().await?["recorded"], 0, "nothing waits any more");
    assert_eq!(logs(&world)?.0, once, "written once");
    Ok(())
}

#[test]
fn a_kit_with_a_plan_says_its_new_works_start_with_an_outline() -> Tested {
    let folder = tempfile::tempdir()?;
    std::fs::write(
        folder.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    let space = Space::open(folder.path().to_string_lossy().into_owned())?;
    assert!(space.new_tree_outline("long-form-narrative".to_owned()));
    assert!(!space.new_tree_outline("poetry".to_owned()));
    Ok(())
}
