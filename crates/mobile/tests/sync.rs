//! The bridge's side of the sync, against a real Mac made of the engine's hub with an engine behind it: the first copy on a phone
//! with no works, a conflict that reaches the phone and the choice that settles it.

use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use vivarium_engine::{Agents, Engine, Hub, HubConfig, PairingPayload};
use vivarium_mobile::{
    DeviceIdentity, LinkedMac, MacLink, PartView, Reviewed, SaveOutcome, Space,
    confirmation_digits, new_device_identity, pair_with_mac, sync_progress,
};

type Tested = Result<(), Box<dyn std::error::Error>>;

/// How far a sync has got is one value for the whole process, so the tests that sync take turns.
static SYNCING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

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
        host: Some(Arc::new(engine)),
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

    /// Asks the Mac for the work's conversations, and says whether anything came from the Mac meanwhile.
    async fn ask(&self, hub: &Hub, sync_first: bool) -> Result<bool, Box<dyn std::error::Error>> {
        let before = self.space.arrivals();
        let link = MacLink {
            key_der: self.me.key_der.clone(),
            certificate_der: self.me.certificate_der.clone(),
            fingerprint: self.linked.fingerprint.clone(),
            port: hub.port().unwrap_or(self.linked.port),
            addresses: vec!["127.0.0.1".to_owned()],
            device_name: "iPhone de prueba".to_owned(),
        };
        let call = r#"{"type":"conversations","workId":"work"}"#;
        self.space.ai_ask(link, call.to_owned(), sync_first).await?;
        Ok(self.space.arrivals() != before)
    }

    /// What tells the passages the sheet of the first conflict shows from any others.
    fn shown(&self) -> Result<String, Box<dyn std::error::Error>> {
        let state: serde_json::Value = serde_json::from_str(&self.space.sync_state()?)?;
        let stamp = state["conflicts"][0]["stamp"].as_str();
        Ok(stamp.ok_or("nothing waits")?.to_owned())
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
            .resolve_sync_conflict(PART.to_owned(), "other".to_owned(), phone.shown()?)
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

/// She chooses the Mac's text: it is written on the phone and nothing is left waiting. A choice over anything but what she was shown
/// settles nothing.
async fn assert_choosing_the_mac_settles_it(mac: &Mac, phone: &Phone) -> Tested {
    let choose = |stamp| {
        let (path, choice) = (PART.to_owned(), "mac".to_owned());
        phone.space.resolve_sync_conflict(path, choice, stamp)
    };
    assert_eq!(choose("another".to_owned())?, "changed");
    assert_eq!(choose(phone.shown()?)?, "done");
    assert_eq!(phone.sync(&mac.hub).await?["conflicts"], 0);
    let macs = std::fs::read_to_string(mac.space.path().join(PART))?;
    assert_eq!(phone.part()?, macs);
    assert!(macs.contains("Segunda, del Mac."));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_with_no_works_gets_the_macs_space_and_a_conflict_is_settled_by_a_choice() -> Tested
{
    let _turn = SYNCING.lock().await;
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

#[tokio::test(flavor = "multi_thread")]
async fn what_a_request_brings_from_the_mac_is_counted_whoever_asked_for_it() -> Tested {
    let _turn = SYNCING.lock().await;
    let mac = start_mac()?;
    let (me, linked) = pair_phone(&mac.hub).await?;
    let phone = Phone::open(me, linked)?;
    // A phone that has met no Mac's space takes it with whatever it asks first.
    assert!(phone.ask(&mac.hub, false).await?);
    assert_eq!(phone.space.works()?.len(), 1);
    // The sync the app starts afterwards has nothing left to bring, so its report alone would leave the screens empty.
    assert_eq!(phone.sync(&mac.hub).await?["received"], 0);
    assert!(!phone.ask(&mac.hub, true).await?);
    assert_a_conflict_is_news_once(&mac, &phone).await
}

/// What waits for her choice is news the first time a request finds it, and not each time after.
async fn assert_a_conflict_is_news_once(mac: &Mac, phone: &Phone) -> Tested {
    both_change_the_same_paragraph(mac, phone)?;
    assert!(phone.ask(&mac.hub, true).await?);
    assert_the_conflict_is_told(phone)?;
    assert!(!phone.ask(&mac.hub, true).await?);
    Ok(())
}

/// Her words over the part she has open, as the writing screen saves them.
fn write_in_the_part(
    space: &Space,
    view: &PartView,
) -> Result<SaveOutcome, Box<dyn std::error::Error>> {
    Ok(space.save_part(
        "work".to_owned(),
        "branches/part-1.md".to_owned(),
        view.blocks_json.replace("Segunda frase.", "Segunda, suya."),
        view.revision.clone(),
        false,
        None,
    )?)
}

/// The Mac deletes the part she has open on the phone: her save writes nothing in its place, and once she asks for it back the same
/// save goes through.
#[tokio::test(flavor = "multi_thread")]
async fn a_part_deleted_on_the_mac_takes_no_words_until_she_asks_for_it_back() -> Tested {
    let _turn = SYNCING.lock().await;
    let mac = start_mac()?;
    let (me, linked) = pair_phone(&mac.hub).await?;
    let phone = Phone::open(me, linked)?;
    assert_the_first_copy(&mac, &phone).await?;
    let (work, part) = ("work".to_owned(), "branches/part-1.md".to_owned());
    let view = phone.space.open_part(work.clone(), part.clone())?;

    std::fs::remove_file(mac.space.path().join(PART))?;
    phone.sync(&mac.hub).await?;
    assert!(phone.space.part_stamp(work, part).is_err());
    let saved = write_in_the_part(&phone.space, &view)?;
    assert!(matches!(saved, SaveOutcome::Conflict), "{saved:?}");
    assert!(phone.part().is_err(), "nothing is written in its place");
    assert_back_it_takes_her_words(&phone, &view)
}

/// She asks for the part back, and what she wrote while it was gone goes into it.
fn assert_back_it_takes_her_words(phone: &Phone, view: &PartView) -> Tested {
    let back = phone
        .space
        .recover_part("work".to_owned(), "branches/part-1.md".to_owned());
    assert!(matches!(back, Reviewed::Done { .. }), "{back:?}");
    assert_eq!(phone.part()?, TEXT);
    let saved = write_in_the_part(&phone.space, view)?;
    assert!(matches!(saved, SaveOutcome::Saved { .. }), "{saved:?}");
    assert_eq!(
        phone.part()?,
        TEXT.replace("Segunda frase.", "Segunda, suya.")
    );
    Ok(())
}

/// E113: a picture of a piece bigger than one frame, so that it travels in parts.
fn picture(first: u8) -> Vec<u8> {
    (0..300_000_u32)
        .map(|n| first.wrapping_add(u8::try_from(n % 251).unwrap_or(0)))
        .collect()
}

/// The phone puts a picture above its part, and the Mac receives the part and the file.
async fn assert_the_phones_picture_reaches_the_mac(mac: &Mac, phone: &Phone) -> Tested {
    let part = phone
        .space
        .open_part("work".to_owned(), "branches/part-1.md".to_owned())?;
    let source = phone.dir.path().join(".picked.heic");
    std::fs::write(&source, picture(1))?;
    let put = phone.space.put_part_cover(
        "work".to_owned(),
        "branches/part-1.md".to_owned(),
        source.to_string_lossy().into_owned(),
        "faro.heic".to_owned(),
        part.revision,
    );
    assert!(matches!(put, Reviewed::Done { .. }), "{put:?}");
    phone.sync(&mac.hub).await?;
    let macs = std::fs::read_to_string(mac.space.path().join(PART))?;
    assert_eq!(macs, phone.part()?);
    assert!(
        macs.contains("x-vivarium-cover:") && macs.contains("part-1.assets/faro.heic"),
        "{macs}"
    );
    let file = "work/branches/part-1.assets/faro.heic";
    assert_eq!(std::fs::read(mac.space.path().join(file))?, picture(1));
    Ok(())
}

/// The Mac gives the part another picture, and the phone receives the part and the file.
async fn assert_the_macs_picture_reaches_the_phone(mac: &Mac, phone: &Phone) -> Tested {
    let file = "work/branches/part-1.assets/muelle.png";
    std::fs::write(mac.space.path().join(file), picture(2))?;
    let part = std::fs::read_to_string(mac.space.path().join(PART))?;
    std::fs::write(
        mac.space.path().join(PART),
        part.replace("part-1.assets/faro.heic", "part-1.assets/muelle.png"),
    )?;
    phone.sync(&mac.hub).await?;
    assert_eq!(std::fs::read(phone.dir.path().join(file))?, picture(2));
    let cover = phone
        .space
        .part_cover("work".to_owned(), "branches/part-1.md".to_owned())?;
    assert!(cover.contains("muelle.png"), "{cover}");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_header_picture_travels_with_its_part_from_the_phone_to_the_mac_and_back() -> Tested {
    let _turn = SYNCING.lock().await;
    let mac = start_mac()?;
    let (me, linked) = pair_phone(&mac.hub).await?;
    let phone = Phone::open(me, linked)?;
    assert_the_first_copy(&mac, &phone).await?;
    assert_the_phones_picture_reaches_the_mac(&mac, &phone).await?;
    assert_the_macs_picture_reaches_the_phone(&mac, &phone).await
}
