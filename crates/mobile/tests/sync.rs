//! The bridge's side of the sync, against a real Mac made of the engine's hub with an engine behind it: the first copy on a phone
//! with no works, a conflict that reaches the phone and the choice that settles it.

use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use vivarium_engine::{Agents, Engine, Hub, HubConfig, PairingPayload};
use vivarium_mobile::{
    DeviceIdentity, LinkedMac, Space, confirmation_digits, new_device_identity, pair_with_mac,
    sync_progress,
};

type Tested = Result<(), Box<dyn std::error::Error>>;

const PART: &str = "work/branches/part-1.md";
const TEXT: &str = "---\ntype: Branch\nx-vivarium-level: part\ntitle: Parte (I)\n---\n\nPrimera frase.\n\nSegunda frase.\n\nTercera frase.\n";

fn git(root: &std::path::Path, args: &[&str]) -> Tested {
    let status = Command::new("git")
        .args([
            "-c",
            "user.name=Autora",
            "-c",
            "user.email=autora@example.test",
        ])
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .status()?;
    status.success().then_some(()).ok_or("git failed".into())
}

/// The Mac's space: a work with one part, kept in git.
fn mac_space() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    let space = tempfile::tempdir()?;
    for (relative, text) in [
        ("vivarium.yml", "vivarium: 1\nkind: author-space\n"),
        (
            "work/index.md",
            "---\nokf_version: \"0.3\"\ntitle: Mareas\n---\n",
        ),
        (PART, TEXT),
    ] {
        let file = space.path().join(relative);
        std::fs::create_dir_all(file.parent().ok_or("no folder")?)?;
        std::fs::write(file, text)?;
    }
    git(space.path(), &["init", "--quiet", "--initial-branch=main"])?;
    git(space.path(), &["add", "."])?;
    git(space.path(), &["commit", "--quiet", "-m", "Primera"])?;
    Ok(space)
}

/// A Mac: its space and the hub that listens, with the pairing window open.
struct Mac {
    space: tempfile::TempDir,
    hub: Hub,
    _folder: tempfile::TempDir,
    _events: std::sync::mpsc::Receiver<vivarium_engine::EngineEvent>,
}

fn start_mac() -> Result<Mac, Box<dyn std::error::Error>> {
    let space = mac_space()?;
    let (events, receiver) = std::sync::mpsc::channel();
    let engine = Engine::start(events, || "2026-12-21T10:00:00Z".to_owned())?;
    engine.open_space(space.path());
    let folder = tempfile::tempdir()?;
    let hub = Hub::open(HubConfig {
        folder: folder.path().join("hub"),
        name: "Mac de prueba".to_owned(),
        agents: Arc::new(|| Agents {
            claude: false,
            codex: false,
        }),
        clock: Arc::new(SystemTime::now),
        on_change: Arc::new(|| {}),
        sync: Some(Arc::new(engine)),
    })?;
    hub.open_pairing()?;
    Ok(Mac {
        space,
        hub,
        _folder: folder,
        _events: receiver,
    })
}

/// Pairs a new phone with the hub, the author confirming the digits on the Mac.
async fn pair_phone(hub: &Hub) -> Result<(DeviceIdentity, LinkedMac), Box<dyn std::error::Error>> {
    let offer = hub.view().offer.ok_or("no window")?;
    let mut payload: PairingPayload = serde_json::from_str(&offer.payload)?;
    payload.addresses = vec!["127.0.0.1".to_owned()];
    payload.tailscale = Vec::new();
    let code = payload.encode()?;
    let me = new_device_identity("iPhone de prueba".to_owned())?;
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
            "iPhone de prueba".to_owned()
        ),
        author
    );
    Ok((me, linked?))
}

/// A phone with a space and no works, paired with the Mac.
struct Phone {
    dir: tempfile::TempDir,
    space: Space,
    me: DeviceIdentity,
    linked: LinkedMac,
}

impl Phone {
    fn open(me: DeviceIdentity, linked: LinkedMac) -> Result<Self, Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        std::fs::write(
            dir.path().join("vivarium.yml"),
            "vivarium: 1\nkind: author-space\n",
        )?;
        let space = Space::open(dir.path().to_string_lossy().into_owned())?;
        Ok(Self {
            dir,
            space,
            me,
            linked,
        })
    }

    async fn sync(&self, hub: &Hub) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        let report = self
            .space
            .sync_with_mac(
                self.me.key_der.clone(),
                self.me.certificate_der.clone(),
                self.linked.fingerprint.clone(),
                hub.port().unwrap_or(self.linked.port),
                vec!["127.0.0.1".to_owned()],
                "iPhone de prueba".to_owned(),
            )
            .await?;
        Ok(serde_json::from_str(&report)?)
    }

    fn part(&self) -> Result<String, Box<dyn std::error::Error>> {
        Ok(std::fs::read_to_string(self.dir.path().join(PART))?)
    }
}

/// The phone is told of the conflict, and a choice it does not know is refused.
fn assert_the_conflict_is_told(phone: &Phone) -> Tested {
    let state: serde_json::Value = serde_json::from_str(&phone.space.sync_state()?)?;
    assert_eq!(state["conflicts"][0]["path"], PART);
    assert_eq!(
        state["conflicts"][0]["hunks"][0]["mac"],
        "Segunda, del Mac.\n"
    );
    assert!(
        phone
            .space
            .resolve_sync_conflict(PART.to_owned(), "other".to_owned())
            .is_err()
    );
    Ok(())
}

/// The first copy: the phone gets the Mac's work, byte for byte.
async fn assert_the_first_copy(mac: &Mac, phone: &Phone) -> Tested {
    assert!(phone.space.works()?.is_empty());
    assert!(sync_progress().is_none());
    let report = phone.sync(&mac.hub).await?;
    assert_eq!(report["firstCopy"], true);
    assert_eq!(phone.space.works()?.len(), 1);
    assert_eq!(phone.part()?, TEXT);
    Ok(())
}

/// Both change the same paragraph.
fn both_change_the_same_paragraph(mac: &Mac, phone: &Phone) -> Tested {
    std::fs::write(
        phone.dir.path().join(PART),
        TEXT.replace("Segunda frase.", "Segunda, del móvil."),
    )?;
    std::fs::write(
        mac.space.path().join(PART),
        TEXT.replace("Segunda frase.", "Segunda, del Mac."),
    )?;
    Ok(())
}

/// She chooses the Mac's text: it is written on the phone and nothing is left waiting.
async fn assert_choosing_the_mac_settles_it(mac: &Mac, phone: &Phone) -> Tested {
    phone
        .space
        .resolve_sync_conflict(PART.to_owned(), "mac".to_owned())?;
    assert_eq!(phone.sync(&mac.hub).await?["conflicts"], 0);
    let macs = std::fs::read_to_string(mac.space.path().join(PART))?;
    assert_eq!(phone.part()?, macs);
    assert!(macs.contains("Segunda, del Mac."));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_with_no_works_gets_the_macs_space_and_a_conflict_is_settled_by_a_choice() -> Tested
{
    let mac = start_mac()?;
    let (me, linked) = pair_phone(&mac.hub).await?;
    let phone = Phone::open(me, linked)?;
    assert_the_first_copy(&mac, &phone).await?;
    both_change_the_same_paragraph(&mac, &phone)?;
    // The phone keeps hers and is told about it.
    assert_eq!(phone.sync(&mac.hub).await?["conflicts"], 1);
    assert_the_conflict_is_told(&phone)?;
    assert_choosing_the_mac_settles_it(&mac, &phone).await
}
