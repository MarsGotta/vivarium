//! The library on the phone (P2, P4; E78–E80): what a tree is at, putting it away, its name and the order of the list, written
//! as the desktop writes them; the folders that are not in the library; and «Eliminar…», which a real Mac behind the hub carries
//! out into a Trash of the test's own.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use serde_json::Value;
use vivarium_engine::{Agents, Engine, Hub, HubConfig, PairingPayload, Services};
use vivarium_mobile::{MacLink, Space, confirmation_digits, new_device_identity, pair_with_mac};

type Tested = Result<(), Box<dyn std::error::Error>>;

const WORK: &str = "tidewater";
const NAME: &str = "iPhone de prueba";

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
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

fn space_of(folder: &Path) -> Result<Space, Box<dyn std::error::Error>> {
    Ok(Space::open(folder.to_string_lossy().into_owned())?)
}

/// The invented space with its tree, one folder to bring in and one of loose notes.
fn phone_space() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    let folder = tempfile::tempdir()?;
    copy(&fixtures().join("tidewater-space"), folder.path())?;
    copy(
        &fixtures().join("legacy-tidewater-space/tidewater"),
        &folder.path().join("cuaderno-azul"),
    )?;
    let notes = folder.path().join("recetas-y-notas");
    std::fs::create_dir_all(&notes)?;
    std::fs::write(notes.join("pan.md"), "# Pan\n")?;
    std::fs::write(notes.join("sopa.md"), "# Sopa\n")?;
    Ok(folder)
}

fn work(space: &Space, id: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let status: Value = serde_json::from_str(&space.space_status()?)?;
    status["works"]
        .as_array()
        .and_then(|works| works.iter().find(|work| work["id"] == id))
        .cloned()
        .ok_or_else(|| "no such tree".into())
}

#[test]
fn e78_a_state_is_written_in_the_tree_and_taking_it_away_leaves_the_file_as_it_was() -> Tested {
    let folder = phone_space()?;
    let space = space_of(folder.path())?;
    let index = folder.path().join(WORK).join("index.md");
    let before = std::fs::read_to_string(&index)?;

    space.set_tree_state(WORK.to_owned(), Some("paused".to_owned()))?;
    space.set_tree_state(WORK.to_owned(), Some("reviewing".to_owned()))?;
    assert_eq!(work(&space, WORK)?["state"], "reviewing");

    space.set_tree_state(WORK.to_owned(), None)?;
    assert_eq!(std::fs::read_to_string(&index)?, before);
    Ok(())
}

#[test]
fn e79_a_tree_put_away_keeps_its_folder_and_its_state() -> Tested {
    let folder = phone_space()?;
    let space = space_of(folder.path())?;
    space.set_tree_state(WORK.to_owned(), Some("reviewing".to_owned()))?;

    space.archive_tree(WORK.to_owned(), true, None)?;

    assert_eq!(work(&space, WORK)?["archived"], true);
    assert_eq!(work(&space, WORK)?["state"], "reviewing");
    assert!(folder.path().join(WORK).is_dir());
    space.archive_tree(WORK.to_owned(), false, None)?;
    assert_eq!(work(&space, WORK)?["archived"], false);
    Ok(())
}

#[test]
fn a_tree_takes_another_name_and_only_a_state_that_exists() -> Tested {
    let folder = phone_space()?;
    let space = space_of(folder.path())?;

    space.rename_tree(WORK.to_owned(), "Mareas".to_owned())?;
    assert_eq!(work(&space, WORK)?["title"], "Mareas");
    assert!(space.rename_tree(WORK.to_owned(), "  ".to_owned()).is_err());
    assert!(
        space
            .set_tree_state(WORK.to_owned(), Some("half".to_owned()))
            .is_err()
    );
    Ok(())
}

#[test]
fn the_order_of_the_library_is_remembered() -> Tested {
    let folder = phone_space()?;
    assert_eq!(space_of(folder.path())?.library_order(None)?, "\"recent\"");
    space_of(folder.path())?.library_order(Some("state".to_owned()))?;
    assert_eq!(space_of(folder.path())?.library_order(None)?, "\"state\"");
    Ok(())
}

/// Each folder with what can be done with it.
fn listed(offers: &Value) -> Vec<(&str, &str)> {
    offers
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|offer| Some((offer["folder"].as_str()?, offer["can"].as_str()?)))
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn e80_the_folders_that_are_not_in_the_library_say_what_they_are() -> Tested {
    let folder = phone_space()?;
    let space = space_of(folder.path())?;
    space.space_status()?;

    let offers: Value = serde_json::from_str(&space.folder_offers().await?)?;

    assert_eq!(
        listed(&offers),
        [("cuaderno-azul", "import"), ("recetas-y-notas", "unknown")]
    );
    if let Some(out) = std::env::var_os("VIVARIUM_PAYLOADS_OUT") {
        std::fs::write(
            Path::new(&out).join("folder-offers.json"),
            offers.to_string(),
        )?;
    }
    Ok(())
}

/// A Mac on its own copy of the invented space, with a Trash of the test's, never the computer's.
fn open_mac(mac: &Path, keeps: &Path, trash: PathBuf) -> Result<Hub, Box<dyn std::error::Error>> {
    let (events, _events) = std::sync::mpsc::channel();
    let engine = Engine::start(events, || "2026-12-21T10:00:00Z".to_owned())?;
    engine.open_space(mac);
    engine.hand_services(Services {
        trash: Some(Box::new(move |folder| {
            let to = trash.join(folder.file_name().ok_or(std::io::ErrorKind::InvalidInput)?);
            std::fs::rename(folder, &to)?;
            Ok(to)
        })),
        ..Services::default()
    });
    Ok(Hub::open(HubConfig {
        folder: keeps.join("hub"),
        name: "Mac de prueba".to_owned(),
        agents: Arc::new(|| Agents {
            claude: false,
            codex: false,
        }),
        clock: Arc::new(SystemTime::now),
        on_change: Arc::new(|| {}),
        host: Some(Arc::new(engine)),
    })?)
}

/// The code of a pairing window, pointing at this computer only.
fn pairing_code(hub: &Hub) -> Result<String, Box<dyn std::error::Error>> {
    hub.open_pairing()?;
    let offer = hub.view().offer.ok_or("no window")?;
    let mut payload: PairingPayload = serde_json::from_str(&offer.payload)?;
    payload.addresses = vec!["127.0.0.1".to_owned()];
    payload.tailscale = Vec::new();
    Ok(payload.encode()?)
}

async fn pair(hub: &Hub) -> Result<MacLink, Box<dyn std::error::Error>> {
    let me = new_device_identity(NAME.to_owned())?;
    let code = pairing_code(hub)?;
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
    Ok(MacLink {
        key_der: me.key_der,
        certificate_der: me.certificate_der,
        fingerprint: linked?.fingerprint,
        port: hub.port().ok_or("no port")?,
        addresses: vec!["127.0.0.1".to_owned()],
        device_name: NAME.to_owned(),
    })
}

/// A phone that has made its first copy of the Mac's space.
async fn copied_phone(
    link: MacLink,
) -> Result<(tempfile::TempDir, Space), Box<dyn std::error::Error>> {
    let phone = tempfile::tempdir()?;
    let marker = "vivarium: 1\nkind: author-space\n";
    std::fs::write(phone.path().join("vivarium.yml"), marker)?;
    let space = space_of(phone.path())?;
    space
        .sync_with_mac(
            link.key_der,
            link.certificate_der,
            link.fingerprint,
            link.port,
            link.addresses,
            link.device_name,
        )
        .await?;
    Ok((phone, space))
}

#[tokio::test(flavor = "multi_thread")]
async fn e79_eliminar_on_the_phone_is_the_macs_to_do_and_the_tree_then_leaves_the_phone() -> Tested
{
    let (mac, keeps, trash) = (
        tempfile::tempdir()?,
        tempfile::tempdir()?,
        tempfile::tempdir()?,
    );
    copy(&fixtures().join("tidewater-space"), mac.path())?;
    let hub = open_mac(mac.path(), keeps.path(), trash.path().to_owned())?;
    let link = pair(&hub).await?;
    let (phone, space) = copied_phone(link.clone()).await?;
    assert!(phone.path().join(WORK).join("index.md").is_file());

    let said = space.trash_tree_on_mac(link, WORK.to_owned()).await?;

    assert_eq!(said, "done");
    assert!(trash.path().join(WORK).join("index.md").is_file());
    assert!(!mac.path().join(WORK).exists());
    assert!(!phone.path().join(WORK).join("index.md").exists());
    assert!(work(&space, WORK).is_err());
    Ok(())
}
