//! Her notes kept the same on the phone and the Mac, tried against a real Mac (the engine's hub with an engine behind it) and a real
//! phone (the bridge's functions), over real sockets. A note written on the phone and resolved on the Mac is resolved on the phone; a
//! note both changed waits for her on the sync's sheet, and her choice travels at the next sync; what she decided on the phone is in
//! the Mac's decision log once.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};
use vivarium_engine::{Agents, CommentAction, Engine, Hub, HubConfig, PairingPayload};
use vivarium_mobile::{
    DeviceIdentity, MacLink, Reviewed, Space, confirmation_digits, new_device_identity,
    pair_with_mac, pin_clock,
};

type Tested = Result<(), Box<dyn std::error::Error>>;

const NAME: &str = "iPhone de prueba";
const WORK: &str = "mareas";
const PART: &str = "branches/part-1.md";
const PATH: &str = "mareas/branches/part-1.md";
const NOTE: &str = "00000000-0000-4000-8000-0000000000a1";
const BOTH: &str = "00000000-0000-4000-8000-0000000000b2";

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
            "---\ntype: Branch\nx-vivarium-level: part\n---\n\nUna frase con su nota.\n\nOtra frase más.\n",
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
            claude: false,
            codex: false,
        }),
        clock: Arc::new(SystemTime::now),
        on_change: Arc::new(|| {}),
        host: Some(Arc::new(engine.clone())),
    })?)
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
    // The phone writes its notes on the day the Mac's clock stands at.
    pin_clock(Some(1_797_847_200), 0); // 21 December 2026, 10:00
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

fn done(reviewed: Reviewed) -> Result<Value, Box<dyn std::error::Error>> {
    match reviewed {
        Reviewed::Done { json } => Ok(serde_json::from_str(&json)?),
        other => Err(format!("{other:?}").into()),
    }
}

impl World {
    async fn sync(&self) -> Result<Value, Box<dyn std::error::Error>> {
        let link = self.link.clone();
        let report = self
            .space
            .sync_with_mac(
                link.key_der,
                link.certificate_der,
                link.fingerprint,
                self.hub.port().unwrap_or(link.port),
                link.addresses,
                link.device_name,
            )
            .await?;
        Ok(serde_json::from_str(&report)?)
    }

    /// What the phone's review card does, through the bridge: an action on the part's cards over the revision it read.
    fn on_phone(&self, action: &Value) -> Result<Value, Box<dyn std::error::Error>> {
        let part = self.space.open_part(WORK.to_owned(), PART.to_owned())?;
        done(self.space.comment_action(
            WORK.to_owned(),
            PART.to_owned(),
            part.revision,
            action.to_string(),
        )?)
    }

    /// A note on the phone on the first paragraph's first word.
    fn note_on_phone(&self, id: &str, text: &str) -> Tested {
        let part = self.space.open_part(WORK.to_owned(), PART.to_owned())?;
        let blocks: Value = serde_json::from_str(&part.blocks_json)?;
        let block = blocks[0]["id"].as_str().ok_or("no paragraph")?;
        let ranges = json!([{ "blockId": block, "start": 0, "end": 3 }]);
        self.on_phone(&json!({ "kind": "note", "id": id, "ranges": ranges, "text": text }))?;
        Ok(())
    }

    /// The Mac's own engine decides on a card, as the desktop's review does.
    fn on_mac(&self, action: CommentAction) -> Tested {
        let shown = self.mac.open_branch(WORK, PART)?;
        self.mac
            .comment_action(WORK, PART, &shown.revision, action)?;
        Ok(())
    }

    /// How a note stands on the phone, as its review cards show it.
    fn phone_status(&self, id: &str) -> Result<Value, Box<dyn std::error::Error>> {
        let part = self.space.open_part(WORK.to_owned(), PART.to_owned())?;
        let cards = done(self.space.part_comments(
            WORK.to_owned(),
            PART.to_owned(),
            part.revision,
        ))?;
        let card = cards
            .as_array()
            .and_then(|cards| cards.iter().find(|card| card["comment"]["id"] == id))
            .ok_or("no card")?;
        Ok(card["comment"]["status"].clone())
    }

    /// How a note stands on the Mac.
    fn mac_status(&self, id: &str) -> Result<Value, Box<dyn std::error::Error>> {
        let shown = self.mac.open_branch(WORK, PART)?;
        let cards = self.mac.branch_comments(WORK, PART, &shown.revision)?;
        let card = cards
            .iter()
            .find(|card| card.comment.id == id)
            .ok_or("no card")?;
        Ok(serde_json::to_value(card.comment.status)?)
    }

    fn mac_log(&self) -> String {
        std::fs::read_to_string(
            self.mac_space
                .path()
                .join("mareas/.vivarium/decisions.jsonl"),
        )
        .unwrap_or_default()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_note_written_on_the_phone_and_resolved_on_the_mac_is_resolved_on_the_phone() -> Tested {
    let world = world().await?;
    world.note_on_phone(NOTE, "Revisar esta frase.")?;
    assert_eq!(world.sync().await?["notes"], 1);
    assert_eq!(world.mac_status(NOTE)?, "open");
    world.on_mac(CommentAction::Resolve {
        id: NOTE.to_owned(),
    })?;
    world.sync().await?;
    assert_eq!(world.phone_status(NOTE)?, "resolved");
    let report = world.sync().await?;
    assert_eq!(
        (report["notes"].clone(), report["recorded"].clone()),
        (json!(0), json!(0))
    );
    Ok(())
}

/// The note both changed waits on the phone's sheet, her version beside the Mac's.
fn assert_it_waits(world: &World) -> Tested {
    let state: Value = serde_json::from_str(&world.space.sync_state()?)?;
    let conflicts = state["conflicts"].as_array().ok_or("no conflicts")?;
    assert_eq!(conflicts.len(), 1, "{state}");
    let held = &conflicts[0];
    assert_eq!(held["path"], PATH);
    assert_eq!(held["note"]["id"], BOTH);
    assert_eq!(held["note"]["mine"]["status"], "rejected");
    assert_eq!(held["note"]["mac"]["status"], "resolved");
    Ok(())
}

/// A note written on the phone and synced, then rejected on the phone and resolved on the Mac before they meet again.
async fn changed_on_both(world: &World) -> Tested {
    world.note_on_phone(BOTH, "Una nota que cambia en los dos.")?;
    world.sync().await?;
    let rejected = json!({ "kind": "reject", "id": BOTH, "proposal": null, "reason": "estilo" });
    world.on_phone(&rejected)?;
    world.on_mac(CommentAction::Resolve {
        id: BOTH.to_owned(),
    })?;
    world.sync().await?;
    assert_it_waits(world)?;
    assert_eq!(world.mac_status(BOTH)?, "resolved", "the Mac keeps its own");
    Ok(())
}

/// Nothing waits for her any more, and the phone keeps its notes in the work's own records.
fn assert_settled(world: &World) -> Tested {
    let state: Value = serde_json::from_str(&world.space.sync_state()?)?;
    assert_eq!(state["conflicts"], json!([]));
    assert!(world.phone_root.join("mareas/.vivarium/leaves").exists());
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_note_both_changed_waits_for_her_choice_and_her_choice_reaches_the_mac_once() -> Tested {
    let world = world().await?;
    changed_on_both(&world).await?;
    let (path, id) = (PATH.to_owned(), BOTH.to_owned());
    let state: Value = serde_json::from_str(&world.space.sync_state()?)?;
    let shown = state["conflicts"][0]["stamp"].as_str().ok_or("no stamp")?;
    let mine = "mine".to_owned();
    let how = world
        .space
        .resolve_note_conflict(path, id, mine, shown.to_owned())?;
    assert_eq!(how, "done");
    let report = world.sync().await?;
    assert_eq!(report["recorded"], 1, "{report}");
    assert_eq!(world.mac_status(BOTH)?, "rejected", "hers reached the Mac");
    let log = world.mac_log();
    assert!(log.contains("\"kind\":\"rejectComment\""), "{log}");
    world.sync().await?;
    assert_eq!(world.mac_log(), log, "written once");
    assert_settled(&world)
}
