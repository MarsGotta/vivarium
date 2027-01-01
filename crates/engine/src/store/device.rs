//! What a device remembers of its copy, kept inside `.git`, so it is never uploaded: each device has its own.

use std::io;
use std::path::Path;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

const SETTINGS: &str = "vivarium-cloud.json";
/// The line of a version's message that says which device made it.
pub(crate) const DEVICE_LINE: &str = "Vivarium-Device";
/// The device's own mark, beside its name: two devices can be called the same.
pub(crate) const DEVICE_ID_LINE: &str = "Vivarium-Device-Id";

/// The copy of a space, as one device knows it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Settings {
    pub(crate) address: String,
    /// The user she gave; the key is kept by the app, never here.
    pub(crate) user: Option<String>,
    /// Whether `user` is an account signed in at GitHub, whose token the app keeps.
    pub(crate) github: bool,
    pub(crate) device_id: String,
    pub(crate) device_name: String,
    /// The commit the space was at when it was connected: what is before it without a device was made here.
    pub(crate) since: Option<String>,
    /// The commit of this device the copy last took.
    pub(crate) pushed: Option<String>,
    /// When this device last caught up, in seconds since 1970.
    pub(crate) caught_up_at: Option<u32>,
}

fn read<T: DeserializeOwned>(root: &Path, name: &str) -> Option<T> {
    let bytes = std::fs::read(root.join(".git").join(name)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Puts the whole of a file in place at once.
fn write(root: &Path, name: &str, value: &impl Serialize) -> io::Result<()> {
    let dir = root.join(".git");
    let mut file = tempfile::NamedTempFile::new_in(&dir)?;
    serde_json::to_writer(&mut file, value)?;
    file.persist(dir.join(name)).map_err(|error| error.error)?;
    Ok(())
}

/// The copy of the space; none while it has none.
pub(crate) fn settings(root: &Path) -> Option<Settings> {
    let mut found: Settings = read(root, SETTINGS)?;
    // The id is part of a ref's name: only what `device_id` makes one of is taken.
    found.device_id.retain(|c| c.is_alphanumeric() || c == '-');
    Some(found)
}

pub(crate) fn save(root: &Path, settings: &Settings) -> io::Result<()> {
    write(root, SETTINGS, settings)
}

/// Forgets the copy on this device. Nothing of the space and nothing of the copy changes.
pub(crate) fn forget(root: &Path) -> io::Result<()> {
    std::fs::remove_file(root.join(".git").join(SETTINGS))
}

/// The line a version of a connected space carries, so that the other devices can say where it was made.
pub(crate) fn trailer(root: &Path, device: Option<&str>) -> Option<String> {
    let settings = settings(root)?;
    let name = device.unwrap_or(&settings.device_name);
    let name: String = name.chars().filter(|ch| !ch.is_control()).collect();
    let mark = &settings.device_id;
    (!name.is_empty()).then(|| format!("{DEVICE_LINE}: {name}\n{DEVICE_ID_LINE}: {mark}"))
}

/// The file that says a folder is being filled from the copy, and by whom: the copy's address, the user and the device's name.
pub(crate) const PENDING: &str = "vivarium-cloud-bringing";

/// A download that has not ended, with what is needed to go on with it. The key is not in it.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Pending {
    pub(crate) address: String,
    pub(crate) user: Option<String>,
    /// Whether `user` is an account signed in at GitHub.
    #[serde(default)]
    pub(crate) github: bool,
    pub(crate) device: String,
}

/// What a folder was being filled with, when it was cut.
pub(crate) fn pending_download(root: &Path) -> Option<Pending> {
    let pending = std::fs::read(root.join(".git").join(PENDING)).ok()?;
    serde_json::from_slice(&pending).ok()
}

/// Whether a folder is being filled by somebody's download. It says nothing of where from.
pub(crate) fn half_filled(root: &Path) -> bool {
    pending_download(root).is_some()
}
