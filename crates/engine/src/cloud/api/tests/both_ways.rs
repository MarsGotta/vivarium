//! A computer and a phone on the same copy, each way round: what one does, the other ends up with, byte for byte.

mod answers;
mod landing;
mod names;

use std::time::Duration;

use super::*;
use crate::cloud::HASH_FAILS;
use crate::cloud::api::land::{DURING, MEANWHILE};
use crate::cloud::payload::{CloudAnswer, CloudFile, CloudQuestion, CloudQuestionKind, CloudState};

/// Every file of a device that goes to the copy, by the bytes of its name.
fn files(device: &Device) -> Made<BTreeMap<String, Vec<u8>>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![device.root.clone()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            let name = path
                .strip_prefix(&device.root)?
                .to_string_lossy()
                .into_owned();
            if name == ".git" {
                continue;
            }
            if path.is_dir() {
                folders.push(path);
            } else if cloud::uploads(&name) {
                found.insert(name, fs::read(&path)?);
            }
        }
    }
    Ok(found)
}

/// Both catch up until there is nothing left to pass, and hold the same files.
fn same_on_both(mac: &Device, phone: &Device) -> Test {
    for _ in 0..2 {
        mac.catch_up();
        phone.catch_up();
    }
    let (ours, theirs) = (files(mac)?, files(phone)?);
    let names = |held: &BTreeMap<String, Vec<u8>>| held.keys().cloned().collect::<Vec<_>>();
    assert_eq!(names(&ours), names(&theirs));
    for (path, bytes) in &ours {
        assert_eq!(theirs.get(path), Some(bytes), "{path}");
    }
    Ok(())
}

/// A pair, and the two in the order of who acts first.
fn each_way(scenario: fn(&Device, &Device) -> Test) -> Test {
    PHONES.set(Phones::Named);
    for computer_first in [true, false] {
        let (_remote, mac, phone) = pair()?;
        let (one, other) = match computer_first {
            true => (&mac, &phone),
            false => (&phone, &mac),
        };
        scenario(one, other)?;
        same_on_both(&mac, &phone)?;
    }
    Ok(())
}

pub(super) const ROPE: &str = "tidewater/notebook/notes/rope.md";

pub(super) fn flag(device: &Device, flag: &str) -> Test {
    let done = Command::new("chflags")
        .arg(flag)
        .arg(device.root.join(ROPE))
        .status()?;
    Ok(done.success().then_some(()).ok_or("chflags failed")?)
}

/// A file both hold, locked on the Mac and then changed on the iPhone.
pub(super) fn locked_and_changed() -> Made<(Remote, Device, Device)> {
    let (remote, mac, phone) = pair()?;
    mac.write(ROPE, "Rope.\n")?;
    mac.catch_up();
    phone.catch_up();
    flag(&mac, "uchg")?;
    phone.write(ROPE, "Lantern.\n")?;
    phone.catch_up();
    mac.catch_up();
    mac.catch_up();
    Ok((remote, mac, phone))
}
