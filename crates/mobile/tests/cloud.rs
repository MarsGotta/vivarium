//! The copy in the cloud as the screens ask for it, against a bare repository on this computer.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};

use vivarium_mobile::{PhoneKeys, Space};

type Tested = Result<(), Box<dyn std::error::Error>>;

#[derive(Default)]
struct Keychain(Mutex<BTreeMap<(String, String), String>>);

impl Keychain {
    fn kept(&self) -> std::sync::MutexGuard<'_, BTreeMap<(String, String), String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl PhoneKeys for Keychain {
    fn key(&self, address: String, user: String) -> Option<String> {
        self.kept().get(&(address, user)).cloned()
    }

    fn keep(&self, address: String, user: String, key: String) -> bool {
        self.kept().insert((address, user), key);
        true
    }

    fn forget(&self, address: String, user: String) {
        self.kept().remove(&(address, user));
    }
}

const MARK: &str = "vivarium: 1\nkind: author-space\n";

/// The app's documents: the space beside the device's own folder.
fn documents(files: &[(&str, &str)]) -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    let documents = tempfile::tempdir()?;
    fs::create_dir_all(documents.path().join("device"))?;
    fs::create_dir_all(documents.path().join("space"))?;
    for (path, text) in [("vivarium.yml", MARK)].iter().chain(files) {
        let file = documents.path().join("space").join(path);
        fs::create_dir_all(file.parent().ok_or("no folder")?)?;
        fs::write(file, text)?;
    }
    Ok(documents)
}

fn opened(documents: &Path, keys: &Arc<Keychain>) -> Result<Space, Box<dyn std::error::Error>> {
    let folder = fs::canonicalize(documents.join("space"))?;
    let space = Space::open(folder.to_string_lossy().into_owned())?;
    let device = documents.join("device").to_string_lossy().into_owned();
    space.start_cloud(device, Arc::clone(keys) as Arc<dyn PhoneKeys>)?;
    Ok(space)
}

fn asked(remote: &Path, device: &str) -> String {
    serde_json::json!({ "address": remote, "device": device, "github": false }).to_string()
}

fn value(text: &str) -> Result<serde_json::Value, serde_json::Error> {
    serde_json::from_str(text)
}

/// Waits for the turns in the background to leave the copy and the device the same.
async fn up_to_date(space: &Space) -> Tested {
    for _ in 0..600 {
        let status = value(&space.cloud_status().await?)?;
        if status["state"]["type"] == "upToDate" {
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    Err(space.cloud_status().await?.into())
}

/// Whether what was answered says `kind`.
fn says(told: &str, kind: &str) -> Tested {
    assert_eq!(value(told)?["type"], kind, "{told}");
    Ok(())
}

/// An empty copy: a bare repository of this computer.
fn bare(remote: &Path) -> Tested {
    let made = Command::new("git")
        .args(["init", "--quiet", "--bare", "."])
        .current_dir(remote)
        .status()?;
    assert!(made.success());
    Ok(())
}

const INDEX: &str = "---\nokf_version: \"0.3\"\ntitle: Mareas\n---\n";

/// A phone with a work of its own, connected to the empty copy at `remote`.
async fn first_copy(remote: &Path, keys: &Arc<Keychain>) -> Tested {
    let documents = documents(&[("mareas/index.md", INDEX)])?;
    let phone = opened(documents.path(), keys)?;
    says(&phone.connect_cloud(asked(remote, "iPhone")).await?, "done")?;
    up_to_date(&phone).await
}

#[tokio::test]
async fn e128_the_screens_connect_bring_and_disconnect() -> Tested {
    let remote = tempfile::tempdir()?;
    bare(remote.path())?;
    let keys = Arc::new(Keychain::default());
    first_copy(remote.path(), &keys).await?;

    second_device(remote.path(), &keys).await
}

/// An empty iPad looks for that copy, brings it, reads its changes and disconnects.
async fn second_device(remote: &Path, keys: &Arc<Keychain>) -> Tested {
    let second = documents(&[])?;
    let pad = opened(second.path(), keys)?;
    says(&pad.find_cloud_copy(asked(remote, "iPad")).await?, "found")?;
    says(&pad.bring_cloud_space(asked(remote, "iPad")).await?, "done")?;
    let brought = fs::read_to_string(second.path().join("space/mareas/index.md"))?;
    assert_eq!(brought, INDEX);
    changes_and_goodbye(&pad).await
}

async fn changes_and_goodbye(pad: &Space) -> Tested {
    up_to_date(pad).await?;
    assert!(value(&pad.cloud_changes().await?)?.is_array());
    let left = value(&pad.disconnect_cloud().await?)?;
    assert_eq!(left["state"]["type"], "notConnected", "{left}");
    Ok(())
}

/// What another device wrote is told to the screens once, with its name and its files.
#[tokio::test]
async fn e121_the_screens_learn_what_another_device_brought() -> Tested {
    let remote = tempfile::tempdir()?;
    bare(remote.path())?;
    let keys = Arc::new(Keychain::default());
    let first = documents(&[("mareas/index.md", INDEX)])?;
    let phone = connected(first.path(), remote.path(), &keys).await?;
    assert_eq!(phone.cloud_arrived()?, None);

    second_writes(remote.path(), &keys).await?;
    phone.catch_up_cloud();
    let came = arrived(&phone).await?;
    assert_eq!(came["device"], "iPad");
    assert!(came["paths"].to_string().contains("mareas"), "{came}");
    assert_eq!(phone.cloud_arrived()?, None);
    Ok(())
}

async fn connected(
    documents: &Path,
    remote: &Path,
    keys: &Arc<Keychain>,
) -> Result<Space, Box<dyn std::error::Error>> {
    let phone = opened(documents, keys)?;
    says(&phone.connect_cloud(asked(remote, "iPhone")).await?, "done")?;
    up_to_date(&phone).await?;
    Ok(phone)
}

/// An iPad brings the copy, writes in the tree's index and uploads it.
async fn second_writes(remote: &Path, keys: &Arc<Keychain>) -> Tested {
    let second = documents(&[])?;
    let ipad = opened(second.path(), keys)?;
    let brought = ipad.bring_cloud_space(asked(remote, "iPad")).await?;
    says(&brought, "done")?;
    up_to_date(&ipad).await?;
    let file = second.path().join("space/mareas/index.md");
    fs::write(file, format!("{INDEX}\nEl faro seguía encendido.\n"))?;
    ipad.record_version();
    ipad.catch_up_cloud();
    uploaded(remote, "El faro").await
}

/// Waits until the copy itself holds `words`: a device says it is up to date until its turn starts.
async fn uploaded(remote: &Path, words: &str) -> Tested {
    for _ in 0..600 {
        let found = Command::new("git")
            .args(["log", "--all", "--format=%H", "-S", words])
            .current_dir(remote)
            .output()?;
        if !found.stdout.is_empty() {
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    Err("the iPad did not upload".into())
}

async fn arrived(space: &Space) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    for _ in 0..600 {
        if let Some(came) = space.cloud_arrived()? {
            return Ok(value(&came)?);
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    Err("nothing arrived".into())
}
