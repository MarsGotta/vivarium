//! The samples the phone's tests read (`mobile/__tests__/payloads/`) are what the bridge says today. Each one is made again from a
//! copy of its fixture, with the clock and the dates of the copied files pinned, and compared with its file; when a file the engine
//! writes itself was written counts for nothing. To write anew the ones that differ:
//!
//! `WRITE_SAMPLES=1 cargo test --locked -p vivarium-mobile --test payloads`
//!
//! The samples no code here makes are written by hand and are named in `BY_HAND`.

mod docs;
mod new_tree;
mod notebook;
mod review;
mod roots;
mod settings;
mod space;

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use serde_json::Value;
use vivarium_mobile::{MobileError, pin_clock};

type Tested = Result<(), Box<dyn Error>>;
/// The samples a module makes, each by the name of its file under `payloads/`.
type Made = Result<Vec<(String, Value)>, Box<dyn Error>>;

/// 15 December 2026, 09:41, one hour east of UTC.
const NOW: u32 = 1_797_324_060;
const ZONE: i32 = 3_600;

/// The samples no code here makes, kept by hand: what a Mac answers about a folder it is bringing in, the folders of the
/// Biblioteca that a test sets up, and the answers of iOS's spell checker.
const BY_HAND: [&str; 7] = [
    "bring-in/bring-in-decided.json",
    "bring-in/bring-in-done.json",
    "bring-in/bring-in-local.json",
    "bring-in/bring-in-proposal.json",
    "folder-offers.json",
    "spelling/check.json",
    "spelling/proof.json",
];

/// A copy of the fixture `name`, which the engine may index and write in.
fn fixture(name: &str) -> Result<tempfile::TempDir, Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    copy_fixture(name, dir.path())?;
    Ok(dir)
}

fn copy_fixture(name: &str, to: &Path) -> Tested {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
    copy(&fixtures.join(name), to)
}

fn copy(from: &Path, to: &Path) -> Tested {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
            date(&target)?;
        }
    }
    Ok(())
}

/// A copy keeps the day of the checkout, and some samples say when a text was last written.
fn date(file: &Path) -> Tested {
    let written = UNIX_EPOCH + Duration::from_secs(u64::from(NOW));
    fs::File::options()
        .write(true)
        .open(file)?
        .set_modified(written)?;
    Ok(())
}

fn path_of(dir: &tempfile::TempDir) -> String {
    dir.path().to_string_lossy().into_owned()
}

/// One sample from what the bridge answered.
fn sample(
    name: &str,
    json: Result<String, MobileError>,
) -> Result<(String, Value), Box<dyn Error>> {
    Ok((name.to_owned(), serde_json::from_str(&json?)?))
}

fn samples_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mobile/__tests__/payloads")
}

/// Every sample there is code for.
fn made() -> Made {
    pin_clock(Some(NOW), ZONE);
    let mut all = docs::samples()?;
    all.extend(notebook::samples()?);
    all.extend(review::samples()?);
    all.extend(roots::samples()?);
    all.extend(new_tree::samples()?);
    all.extend(settings::samples()?);
    all.extend(space::samples()?);
    Ok(all)
}

/// A value with when a file was written, which the disk says, given as NOW: `updatedAt`, and an `at` counted in seconds.
fn settle(value: &mut Value) {
    match value {
        Value::Object(map) => map.iter_mut().for_each(|(key, value)| {
            if value.is_number() && (key == "updatedAt" || key == "at") {
                *value = NOW.into();
            } else {
                settle(value);
            }
        }),
        Value::Array(list) => list.iter_mut().for_each(settle),
        _ => {}
    }
}

/// Whether the file of the sample `name` says what was `made`. When the samples are being written, one that does not is written
/// anew and then says it.
fn says(name: &str, mut made: Value) -> Result<bool, Box<dyn Error>> {
    let file = samples_folder().join(name);
    let mut kept: Value = serde_json::from_str(&fs::read_to_string(&file)?)?;
    settle(&mut kept);
    settle(&mut made);
    if kept == made {
        return Ok(true);
    }
    let writing = std::env::var_os("WRITE_SAMPLES").is_some();
    if writing {
        fs::write(&file, format!("{}\n", serde_json::to_string_pretty(&made)?))?;
    }
    Ok(writing)
}

/// Every file of the samples' folder, by its name under it.
fn kept() -> Result<BTreeSet<String>, Box<dyn Error>> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(samples_folder())? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_dir() {
            for inner in fs::read_dir(entry.path())? {
                let inner = inner?.file_name();
                names.insert(format!("{name}/{}", inner.to_string_lossy()));
            }
        } else {
            names.insert(name);
        }
    }
    Ok(names)
}

#[test]
fn the_samples_the_phones_tests_read_are_what_the_bridge_says() -> Tested {
    let mut named: BTreeSet<String> = BY_HAND.map(str::to_owned).into_iter().collect();
    let mut old = Vec::new();
    for (name, made) in made()? {
        if !says(&name, made)? {
            old.push(name.clone());
        }
        named.insert(name);
    }
    assert!(
        old.is_empty(),
        "these samples no longer say what the bridge says: {old:?}. Write them anew with \
         `WRITE_SAMPLES=1 cargo test --locked -p vivarium-mobile --test payloads`"
    );
    assert_eq!(kept()?, named, "a sample is made here or named in BY_HAND");
    Ok(())
}
