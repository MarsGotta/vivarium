//! The copy in the cloud, with a bare repository in a temporary folder as the copy and two spaces as two devices. Nothing here
//! reaches the network, a real service or anybody's key.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, mpsc};

use super::*;
use crate::store::cloud::{CloudLeftWhy, SummaryKind};
use crate::store::{self, cloud};

type Test = Result<(), Box<dyn Error>>;
type Made<T> = Result<T, Box<dyn Error>>;

const PART: &str = "tidewater/branches/part-1.md";
const NORA: &str = "tidewater/roots/characters/nora.md";
const LOG: &str = "tidewater/.vivarium/decisions.jsonl";
const BEFORE: &str = "---\ntype: part\n---\n\nThe tide came in.\n\nNora waited by the door.\n\nThe lamp stayed off.\n";
const NORA_BEFORE: &str = "---\ntype: Character\nx-vivarium-properties:\n  - name: Coat\n    holds: text\n    values:\n      - value: blue\n  - name: Boat\n    holds: text\n    values:\n      - value: none\n---\n\nShe mends nets.\n";

fn git(folder: &Path, args: &[&str]) -> Made<String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(folder)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned().into());
    }
    Ok(String::from_utf8(out.stdout)?)
}

/// An empty repository that stands for the copy.
struct Remote(tempfile::TempDir);

impl Remote {
    fn new() -> Made<Self> {
        let folder = tempfile::tempdir()?;
        git(folder.path(), &["init", "--quiet", "--bare", "."])?;
        git(folder.path(), &["config", "uploadpack.allowFilter", "true"])?;
        Ok(Remote(folder))
    }

    fn address(&self) -> String {
        self.0.path().to_string_lossy().into_owned()
    }

    fn files(&self) -> Made<Vec<String>> {
        let told = git(self.0.path(), &["ls-tree", "-r", "--name-only", "main"])?;
        Ok(told.lines().map(str::to_owned).collect())
    }

    fn every_path_ever(&self) -> Made<String> {
        git(self.0.path(), &["log", "--all", "--name-only", "--format="])
    }

    fn head(&self) -> Made<String> {
        git(self.0.path(), &["rev-parse", "main"])
    }
}

#[derive(Default)]
struct Keys(Mutex<BTreeMap<String, String>>);

impl CloudKeys for Keys {
    fn key(&self, address: &str, _user: &str) -> Option<String> {
        self.0.lock().ok()?.get(address).cloned()
    }

    fn keep(&self, address: &str, _user: &str, key: &str) -> io::Result<()> {
        if let Ok(mut kept) = self.0.lock() {
            kept.insert(address.to_owned(), key.to_owned());
        }
        Ok(())
    }

    fn forget(&self, address: &str, _user: &str) {
        if let Ok(mut kept) = self.0.lock() {
            kept.remove(address);
        }
    }
}

struct Device {
    engine: Engine,
    root: PathBuf,
    name: &'static str,
    events: mpsc::Receiver<EngineEvent>,
    _folder: tempfile::TempDir,
}

/// Which of a test's devices keep their versions as a phone does, with libgit2 and its own talk with the copy.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phones {
    /// None: every device runs the computer's git.
    None,
    /// The ones called as phones are, beside a computer.
    Named,
    All,
}

thread_local! {
    static PHONES: std::cell::Cell<Phones> = const { std::cell::Cell::new(Phones::None) };
}

fn is_phone(name: &str) -> bool {
    match PHONES.get() {
        Phones::None => false,
        Phones::Named => name != "Mac",
        Phones::All => true,
    }
}

fn engine(name: &str) -> Made<(Engine, mpsc::Receiver<EngineEvent>)> {
    let (events, told) = mpsc::channel();
    let now = || "2026-12-27T10:00:00+00:00".to_owned();
    let engine = if is_phone(name) {
        Engine::start_on_phone(events, now)?
    } else {
        Engine::start(events, now)?
    };
    Ok((engine, told))
}

fn write(root: &Path, path: &str, text: &str) -> Test {
    let path = root.join(path);
    fs::create_dir_all(path.parent().ok_or("no folder")?)?;
    fs::write(path, text)?;
    Ok(())
}

fn request(address: &str, device: &str) -> CloudConnect {
    CloudConnect {
        address: address.to_owned(),
        user: None,
        key: None,
        github: false,
        device: device.to_owned(),
        join: false,
        folder: None,
    }
}

impl Device {
    /// A new device with a space of its own that holds one tree.
    fn with_a_space(name: &'static str) -> Made<Self> {
        let folder = tempfile::tempdir()?;
        let (engine, events) = engine(name)?;
        let parent = fs::canonicalize(folder.path())?;
        engine.choose_space(SpaceChoice {
            folder: parent.to_string_lossy().into_owned(),
            name: Some("Space".to_owned()),
            versions: true,
        })?;
        let root = parent.join("Space");
        let device = Device {
            engine,
            root,
            name,
            events,
            _folder: folder,
        };
        device.seed()?;
        Ok(device)
    }

    /// The files of the space of these tests.
    fn seed(&self) -> Test {
        for (path, text) in [
            (
                "tidewater/index.md",
                "---\nokf_version: \"0.1\"\ntitle: Tidewater\n---\n",
            ),
            (PART, BEFORE),
            (NORA, NORA_BEFORE),
            ("voice/index.md", "# Voice\n"),
            ("practice/practice-log.md", "# Log\n"),
            ("redes/plan.md", "Not for the copy.\n"),
            (LOG, "{\"date\":\"2026-12-01\"}\n"),
        ] {
            self.write(path, text)?;
        }
        Ok(())
    }

    /// A device that brings the space from the copy.
    fn brought(name: &'static str, remote: &Remote) -> Made<Self> {
        let folder = tempfile::tempdir()?;
        let (engine, events) = engine(name)?;
        let root = fs::canonicalize(folder.path())?.join("Space");
        let mut asked = request(&remote.address(), name);
        asked.folder = Some(root.to_string_lossy().into_owned());
        match engine.bring_cloud_space(&asked) {
            CloudOutcome::Done { .. } => {}
            other => return Err(format!("not brought: {other:?}").into()),
        }
        Ok(Device {
            engine,
            root,
            name,
            events,
            _folder: folder,
        })
    }

    fn write(&self, path: &str, text: &str) -> Test {
        write(&self.root, path, text)
    }

    fn read(&self, path: &str) -> Made<String> {
        Ok(fs::read_to_string(self.root.join(path))?)
    }

    fn change(&self, path: &str, was: &str, now: &str) -> Test {
        let text = self.read(path)?;
        assert!(text.contains(was), "{was} is not in {text}");
        self.write(path, &text.replace(was, now))
    }

    fn connect(&self, remote: &Remote) -> Test {
        match self
            .engine
            .connect_cloud(&request(&remote.address(), self.name))?
        {
            CloudOutcome::Done { .. } => {}
            other => return Err(format!("not connected: {other:?}").into()),
        }
        self.catch_up();
        Ok(())
    }

    fn catch_up(&self) {
        self.engine.cloud_catch_up();
    }

    /// Has the space and this installation's note of it say another address for the same copy.
    fn point_at(&self, address: &str) -> Test {
        let mut settings = cloud::settings(&self.root).ok_or("none")?;
        settings.address = address.to_owned();
        cloud::save(&self.root, &settings)?;
        let copy = cloud::Copy {
            address: address.to_owned(),
            auth: None,
            github: None,
        };
        self.engine.note_copy(&self.root, &copy);
        Ok(())
    }

    fn status(&self) -> CloudStatus {
        self.engine.cloud_status()
    }

    fn state(&self) -> CloudState {
        self.status().state
    }

    fn versions_of(&self, path: &str) -> Made<Vec<String>> {
        let listed = store::list(&self.root, &self.root.join(path)).ok_or("no versions")?;
        Ok(listed
            .into_iter()
            .filter_map(|version| {
                let bytes = store::bytes_of(&self.root, &version.id, &self.root.join(path))?;
                String::from_utf8(bytes).ok()
            })
            .collect())
    }

    fn only_question(&self) -> Made<CloudQuestion> {
        let mut questions = self.status().questions;
        assert_eq!(questions.len(), 1, "{questions:?}");
        questions.pop().ok_or_else(|| "none".into())
    }
}

/// Two devices that hold the same space.
fn pair() -> Made<(Remote, Device, Device)> {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let phone = Device::brought("iPhone", &remote)?;
    Ok((remote, mac, phone))
}

#[test]
fn e116_connecting_uploads_the_space_and_what_stays_out_stays() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.write("marca/logo.md", "x")
        .and_then(|()| mac.write("tidewater/.vivarium/index.sqlite", "cache"))?;
    mac.connect(&remote)?;
    assert_eq!(mac.state(), CloudState::UpToDate);
    let files = remote.files()?;
    for there in [
        "vivarium.yml",
        PART,
        NORA,
        "voice/index.md",
        "practice/practice-log.md",
        "tidewater/.vivarium/decisions.jsonl",
    ] {
        assert!(files.iter().any(|file| file == there), "{there}: {files:?}");
    }
    let ever = remote.every_path_ever()?;
    assert!(!ever.contains("redes/") && !ever.contains("marca/") && !ever.contains("sqlite"));
    Ok(())
}

#[test]
fn e117_in_another_place_the_key_is_kept_and_never_written_in_the_space() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    let keys = Arc::new(Keys::default());
    mac.engine.set_cloud_keys(keys.clone());
    let mut asked = request(&remote.address(), "Mac");
    asked.user = Some("nora".to_owned());
    asked.key = Some("not-a-real-key".to_owned());
    let connected = mac.engine.connect_cloud(&asked)?;
    assert!(
        matches!(connected, CloudOutcome::Done { .. }),
        "{connected:?}"
    );
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::UpToDate);
    assert_eq!(
        keys.key(&remote.address(), "nora").as_deref(),
        Some("not-a-real-key")
    );
    let found = Command::new("grep")
        .args(["-r", "not-a-real-key"])
        .arg(&mac.root)
        .status()?;
    assert_eq!(found.code(), Some(1), "the key is in the folder");
    Ok(())
}

/// A repository that holds something that is no space.
fn with_other_things() -> Made<Remote> {
    let other = Remote::new()?;
    let seed = tempfile::tempdir()?;
    write(seed.path(), "code.txt", "x")?;
    let address = other.address();
    for args in [
        &["init", "--quiet", "-b", "main", "."][..],
        &["add", "code.txt"],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "x",
        ],
        &["push", "-q", &address, "main"],
    ] {
        git(seed.path(), args)?;
    }
    Ok(other)
}

#[test]
fn e117_a_repository_with_other_things_is_left_alone() -> Test {
    let other = with_other_things()?;
    let before = other.head()?;
    let mac = Device::with_a_space("Mac")?;
    let refused = mac
        .engine
        .connect_cloud(&request(&other.address(), "Mac"))?;
    assert!(
        matches!(
            refused,
            CloudOutcome::Refused {
                why: CloudRefusal::NotEmpty
            }
        ),
        "{refused:?}"
    );
    assert_eq!(other.head()?, before);
    assert_eq!(mac.state(), CloudState::NotConnected);
    Ok(())
}

#[test]
fn e117_a_copy_that_is_already_there_is_asked_about_first() -> Test {
    let (remote, _mac, _phone) = pair()?;
    let second = Device::with_a_space("iPad")?;
    let asked = second
        .engine
        .connect_cloud(&request(&remote.address(), "iPad"))?;
    assert!(
        matches!(
            &asked,
            CloudOutcome::Refused { why: CloudRefusal::AlreadyACopy { found } } if found.trees == 1
        ),
        "{asked:?}"
    );
    Ok(())
}

#[test]
fn e118_an_address_that_cannot_be_entered_says_why_and_uploads_nothing() -> Test {
    let mac = Device::with_a_space("Mac")?;
    for (address, expected) in [
        ("git@example.invalid:x", CloudRefusal::BadAddress),
        ("https://nora:key@127.0.0.1/x.git", CloudRefusal::BadAddress),
        ("/nothing/is/here", CloudRefusal::BadAddress),
        ("https://127.0.0.1:1/x.git", CloudRefusal::Offline),
    ] {
        let told = mac.engine.connect_cloud(&request(address, "Mac"))?;
        assert!(
            matches!(&told, CloudOutcome::Refused { why } if *why == expected),
            "{address}: {told:?}"
        );
        assert_eq!(mac.state(), CloudState::NotConnected);
    }
    Ok(())
}

fn opened(space: &Path) -> Made<(Engine, mpsc::Receiver<EngineEvent>)> {
    let (engine, events) = engine("Mac")?;
    engine.open_space(space);
    engine.start_versions()?;
    Ok((engine, events))
}

#[test]
fn e119_a_space_inside_icloud_is_not_connected_until_it_is_moved() -> Test {
    let remote = Remote::new()?;
    let folder = tempfile::tempdir()?;
    let drive = fs::canonicalize(folder.path())?.join("Library/Mobile Documents/Space");
    write(&drive, "vivarium.yml", "vivarium: 1\nkind: author-space\n")?;
    let (engine, _events) = opened(&drive)?;
    let told = engine.connect_cloud(&request(&remote.address(), "Mac"))?;
    assert!(
        matches!(
            told,
            CloudOutcome::Refused {
                why: CloudRefusal::InICloud
            }
        ),
        "{told:?}"
    );
    assert!(remote.head().is_err(), "nothing was uploaded");
    let moved = fs::canonicalize(folder.path())?.join("Space");
    engine.move_space_out_of_icloud(&moved.to_string_lossy())?;
    let told = engine.connect_cloud(&request(&remote.address(), "Mac"))?;
    assert!(matches!(told, CloudOutcome::Done { .. }), "{told:?}");
    Ok(())
}

#[test]
fn e120_a_new_version_goes_up_by_itself() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    mac.engine.cloud_tick();
    let before = remote.head()?;
    mac.write(PART, &BEFORE.replace("came in", "went out"))?;
    mac.engine
        .record_for_the_copy(&mac.root)
        .ok_or("not recorded")?;
    mac.engine.cloud_tick();
    assert_ne!(remote.head()?, before);
    assert_eq!(mac.state(), CloudState::UpToDate);
    Ok(())
}

#[test]
fn e121_what_was_written_on_another_device_arrives_without_a_notice_of_outside_changes() -> Test {
    let (_remote, mac, phone) = pair()?;
    phone.write("tidewater/notes/idea.md", "Let it ring.\n")?;
    phone.catch_up();
    mac.catch_up();
    assert_eq!(mac.read("tidewater/notes/idea.md")?, "Let it ring.\n");
    let days = mac.engine.cloud_changes()?;
    let change = days
        .iter()
        .flat_map(|day| &day.changes)
        .find(|change| {
            change
                .files
                .iter()
                .any(|file| file.path == "tidewater/notes/idea.md")
        })
        .ok_or("not listed")?;
    assert_eq!(change.device.as_deref(), Some("iPhone"));
    assert!(!change.here);
    let told: Vec<EngineEvent> = mac.events.try_iter().collect();
    assert!(told.iter().any(
        |event| matches!(event, EngineEvent::CloudArrived { device, .. } if device == "iPhone")
    ));
    assert!(
        !told
            .iter()
            .any(|event| matches!(event, EngineEvent::OutsideFiles(_)))
    );
    Ok(())
}

#[test]
fn e122_without_a_connection_versions_wait_and_go_up_when_it_returns() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    mac.point_at("https://127.0.0.1:1/x.git")?;
    for text in ["went out", "stood still"] {
        mac.write(PART, &BEFORE.replace("came in", text))?;
        mac.engine
            .record_for_the_copy(&mac.root)
            .ok_or("not recorded")?;
    }
    mac.engine.cloud_upload();
    let status = mac.status();
    assert_eq!((status.state, status.pending), (CloudState::Waiting, 2));
    mac.point_at(&remote.address())?;
    mac.engine.cloud_upload();
    let status = mac.status();
    assert_eq!((status.state, status.pending), (CloudState::UpToDate, 0));
    Ok(())
}

/// What one device changes: a passage, a property and a line of the log.
fn change_three(device: &Device, passage: [&str; 2], property: [&str; 2], date: &str) -> Test {
    device.change(PART, passage[0], passage[1])?;
    device.change(NORA, property[0], property[1])?;
    let log = format!("{{\"date\":\"2026-12-01\"}}\n{{\"date\":\"{date}\"}}\n");
    device.write(LOG, &log)
}

fn holds_both(device: &Device) -> Test {
    let part = device.read(PART)?;
    assert!(
        part.contains("turned") && part.contains("came on"),
        "{part}"
    );
    let root = device.read(NORA)?;
    assert!(root.contains("grey") && root.contains("the Gull"), "{root}");
    let log = device.read(LOG)?;
    assert_eq!(log.lines().count(), 3, "{log}");
    assert!(device.status().questions.is_empty());
    Ok(())
}

#[test]
fn e123_changes_to_different_passages_and_properties_join_and_nothing_is_asked() -> Test {
    let (_remote, mac, phone) = pair()?;
    let passage = ["The tide came in.", "The tide turned."];
    change_three(
        &phone,
        passage,
        ["value: blue", "value: grey"],
        "2026-12-02",
    )?;
    phone.catch_up();
    let passage = ["The lamp stayed off.", "The lamp came on."];
    change_three(
        &mac,
        passage,
        ["value: none", "value: the Gull"],
        "2026-12-03",
    )?;
    mac.catch_up();
    phone.catch_up();
    holds_both(&mac).and_then(|()| holds_both(&phone))?;
    let versions = mac.versions_of(PART)?;
    let only = |has: &str, not: &str| versions.iter().any(|v| v.contains(has) && !v.contains(not));
    assert!(
        only("turned", "came on"),
        "the phone's version: {versions:?}"
    );
    assert!(only("came on", "turned"), "the Mac's version: {versions:?}");
    Ok(())
}

/// Both change the same passage; the Mac is the second to catch up.
fn same_passage() -> Made<(Remote, Device, Device)> {
    let (remote, mac, phone) = pair()?;
    phone.change(PART, "Nora waited by the door.", "Nora waited outside.")?;
    phone.catch_up();
    mac.change(PART, "Nora waited by the door.", "Nora did not wait.")?;
    mac.catch_up();
    Ok((remote, mac, phone))
}

fn listed(device: &Device, text: &str) -> Test {
    let versions = device.versions_of(PART)?;
    assert!(versions.iter().any(|v| v.contains(text)), "{versions:?}");
    Ok(())
}

#[test]
fn e124_one_passage_changed_twice_is_asked_and_the_other_version_stays_listed() -> Test {
    let (_remote, mac, _phone) = same_passage()?;
    assert!(
        mac.read(PART)?.contains("did not wait"),
        "she sees this device's"
    );
    let question = mac.only_question()?;
    assert_eq!(question.kind, CloudQuestionKind::Passages);
    assert_eq!(question.device.as_deref(), Some("iPhone"));
    assert_eq!(question.passages.len(), 1);
    assert!(question.passages[0].here.contains("did not wait"));
    assert!(question.passages[0].there.contains("waited outside"));
    listed(&mac, "waited outside")?;
    // Deciding later, she goes on writing and it goes up.
    mac.change(PART, "The lamp stayed off.", "The lamp came on.")?;
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::UpToDate);
    mac.only_question()?;
    mac.engine
        .answer_cloud_question(&question.id, CloudAnswer::Theirs)?;
    let part = mac.read(PART)?;
    assert!(
        part.contains("waited outside") && part.contains("came on"),
        "{part}"
    );
    assert!(!part.contains("did not wait"));
    assert!(mac.status().questions.is_empty());
    listed(&mac, "did not wait")
}

#[test]
fn e124_she_may_keep_both_or_this_one() -> Test {
    let (_remote, mac, _phone) = same_passage()?;
    let question = mac.only_question()?;
    mac.engine
        .answer_cloud_question(&question.id, CloudAnswer::Both)?;
    let part = mac.read(PART)?;
    assert!(
        part.contains("Nora did not wait.\n\nNora waited outside."),
        "{part}"
    );
    let (_remote, mac, _phone) = same_passage()?;
    let question = mac.only_question()?;
    let before = mac.read(PART)?;
    mac.engine
        .answer_cloud_question(&question.id, CloudAnswer::Mine)?;
    assert_eq!(mac.read(PART)?, before);
    assert!(mac.status().questions.is_empty());
    Ok(())
}

/// The iPhone's change goes up first; the Mac catches up after with its own.
fn deleted_and_changed(deleted_on_the_phone: bool) -> Test {
    let (_remote, mac, phone) = pair()?;
    let (gone, kept) = match deleted_on_the_phone {
        true => (&phone, &mac),
        false => (&mac, &phone),
    };
    fs::remove_file(gone.root.join(PART))?;
    kept.change(PART, "came in", "went out")?;
    phone.catch_up();
    mac.catch_up();
    assert!(mac.read(PART)?.contains("went out"));
    let question = mac.only_question()?;
    assert_eq!(question.kind, CloudQuestionKind::Deleted);
    assert_eq!(question.deleted_here, !deleted_on_the_phone);
    mac.engine
        .answer_cloud_question(&question.id, CloudAnswer::Remove)?;
    mac.catch_up();
    phone.catch_up();
    assert!(!mac.root.join(PART).exists() && !phone.root.join(PART).exists());
    Ok(())
}

#[test]
fn e125_deleted_on_one_device_and_changed_on_another_stays_until_she_answers() -> Test {
    deleted_and_changed(true).and_then(|()| deleted_and_changed(false))
}

#[test]
fn e126_a_change_says_what_it_added_and_removed_and_each_device_when_it_caught_up() -> Test {
    let (_remote, mac, phone) = pair()?;
    phone.change(PART, "came in", "went out")?;
    phone.catch_up();
    mac.catch_up();
    let days = mac.engine.cloud_changes()?;
    let change = days
        .first()
        .and_then(|day| day.changes.iter().find(|change| !change.here))
        .ok_or("none")?;
    let detail = mac.engine.cloud_change(&change.id, PART)?;
    assert!(detail.before.ok_or("no before")?.contains("came in"));
    assert!(detail.after.ok_or("no after")?.contains("went out"));
    let devices = mac.status().devices;
    let names: Vec<(&str, bool)> = devices.iter().map(|d| (d.name.as_str(), d.here)).collect();
    assert!(
        names.contains(&("Mac", true)) && names.contains(&("iPhone", false)),
        "{names:?}"
    );
    assert!(devices.iter().all(|device| device.at > 0));
    Ok(())
}

fn trash(device: &Device) -> Test {
    let bin = tempfile::tempdir()?;
    let went = fs::canonicalize(bin.path())?.join("tidewater");
    device.engine.trash_tree("tidewater", |folder| {
        fs::rename(folder, &went)?;
        Ok(went.clone())
    })?;
    Ok(())
}

fn whole_again(device: &Device) -> Test {
    assert_eq!(device.read(PART)?, BEFORE);
    assert_eq!(device.read("tidewater/media/map.png")?, "a picture");
    assert!(device.engine.cloud_deleted_trees()?.is_empty());
    Ok(())
}

#[test]
fn e126_a_change_and_a_deleted_tree_say_their_titles() -> Test {
    let (_remote, mac, phone) = pair()?;
    phone.change(PART, "type: part", "type: part\ntitle: Low water")?;
    phone.catch_up();
    mac.catch_up();
    let days = mac.engine.cloud_changes()?;
    let file = days
        .iter()
        .flat_map(|day| &day.changes)
        .filter(|change| !change.here)
        .flat_map(|change| &change.files)
        .find(|file| file.path == PART)
        .ok_or("no change of the part")?;
    assert_eq!(file.title.as_deref(), Some("Low water"));
    assert!(file.tree.is_some(), "{file:?}");
    trash(&mac)?;
    let gone = mac.engine.cloud_deleted_trees()?;
    assert!(
        gone.first().is_some_and(|tree| tree.title.is_some()),
        "{gone:?}"
    );
    Ok(())
}

const ODD_NAME: &str = "tidewater/notebook/two\nlines.md";
const MISSING_NAME: &str = "tidewater/notebook/what is missing";
const MISSING_TEXT: &str = "tidewater/notebook/a 7 missing.md";

/// Writes on a device the names and sizes a reading of titles can trip on.
fn odd_names(phone: &Device) -> Test {
    let note = |title: &str| format!("---\ntype: Note\ntitle: {title}\n---\n\nWords.\n");
    phone.write("tidewater/notebook/old-name.md", &note("The renamed one"))?;
    phone.catch_up();
    // Vivarium's own versions leave this name out; another program may have put it in one.
    phone.write(ODD_NAME, &note("Two lines"))?;
    git(&phone.root, &["add", "--", ODD_NAME])?;
    git(&phone.root, &["commit", "-q", "-m", "By hand"])?;
    phone.write(MISSING_NAME, &note("Not a text"))?;
    phone.write(MISSING_TEXT, &note("Missing"))?;
    let long = note("Too long to read") + &"w ".repeat(20_000);
    phone.write("tidewater/notebook/long.md", &long)?;
    phone.write("tidewater/media/big.png", &"p".repeat(60_000))?;
    fs::rename(
        phone.root.join("tidewater/notebook/old-name.md"),
        phone.root.join("tidewater/notebook/new-name.md"),
    )?;
    Ok(())
}

#[test]
fn e126_every_title_goes_with_its_own_file_whatever_the_names() -> Test {
    let (_remote, mac, phone) = pair()?;
    odd_names(&phone)?;
    phone.catch_up();
    mac.catch_up();
    let days = mac.engine.cloud_changes()?;
    let told: std::collections::BTreeMap<(&str, bool), Option<&str>> = days
        .iter()
        .flat_map(|day| &day.changes)
        .flat_map(|change| &change.files)
        .map(|file| {
            let gone = file.kind == crate::store::cloud::FileChangeKind::Removed;
            ((file.path.as_str(), gone), file.title.as_deref())
        })
        .collect();
    for (path, gone, title) in [
        (ODD_NAME, false, Some("Two lines")),
        (MISSING_NAME, false, None),
        (MISSING_TEXT, false, Some("Missing")),
        ("tidewater/media/big.png", false, None),
        ("tidewater/notebook/long.md", false, None),
        (
            "tidewater/notebook/new-name.md",
            false,
            Some("The renamed one"),
        ),
        (
            "tidewater/notebook/old-name.md",
            true,
            Some("The renamed one"),
        ),
    ] {
        assert_eq!(told.get(&(path, gone)), Some(&title), "{path:?} {told:#?}");
    }
    Ok(())
}

const UNTITLED: &str = "tidewater/branches/low-water.md";

/// A part with no title of its own, which both devices then change in the same line, and a note with none.
fn two_versions_of_an_untitled_part(mac: &Device, phone: &Device) -> Test {
    let part = "---\ntype: Branch\nx-vivarium-level: part\nx-vivarium-order: 2\n---\n\nThe tide came in.\n";
    phone.write(UNTITLED, part)?;
    phone.catch_up();
    mac.catch_up();
    let note = "---\ntype: Note\n---\n\nNora leaves the lamp on. Then more.\n";
    phone.write(UNTITLED_NOTE, note)?;
    phone.change(UNTITLED, "came in", "went out")?;
    phone.catch_up();
    mac.change(UNTITLED, "came in", "rose")?;
    mac.catch_up();
    Ok(())
}

const UNTITLED_NOTE: &str = "tidewater/notebook/notes/lamp.md";

#[test]
fn e126_e124_a_text_without_a_title_is_called_as_the_lists_call_it() -> Test {
    let (_remote, mac, phone) = pair()?;
    two_versions_of_an_untitled_part(&mac, &phone)?;
    let inside = UNTITLED
        .strip_prefix("tidewater/")
        .ok_or("outside the work")?;
    let nodes = mac.engine.open_work("tidewater")?.nodes;
    let node = nodes.iter().find(|node| node.id == inside);
    let label = node
        .map(|node| node.label.clone())
        .ok_or("no such branch")?;
    let questions = mac.engine.cloud_status().questions;
    let question = questions.first().ok_or("nothing asked")?;
    assert_eq!(question.title.as_ref(), Some(&label), "{question:?}");
    assert_eq!(question.work_id.as_deref(), Some("tidewater"));
    assert_eq!(question.branch_id.as_deref(), Some(inside));
    let days = mac.engine.cloud_changes()?;
    for (path, name) in [
        (UNTITLED_NOTE, "Nora leaves the lamp on"),
        (UNTITLED, label.as_str()),
    ] {
        let mut files = days
            .iter()
            .flat_map(|day| &day.changes)
            .flat_map(|change| &change.files);
        let found = files.find(|file| file.path == path);
        let found = found.and_then(|file| file.title.as_deref());
        assert_eq!(found, Some(name), "{path}");
    }
    Ok(())
}

#[test]
fn e127_e79_a_deleted_tree_leaves_every_device_and_comes_back_whole() -> Test {
    let (_remote, mac, phone) = pair()?;
    mac.write("tidewater/media/map.png", "a picture")?;
    mac.write("tidewater/media/film.mov", &"x".repeat(70_000))?;
    let lost = mac.engine.cloud_would_lose("tidewater")?;
    let lost: Vec<&str> = lost.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(lost, ["tidewater/media/film.mov"]);
    mac.catch_up();
    phone.catch_up();
    assert!(phone.root.join("tidewater/media/map.png").exists());
    trash(&mac)?;
    mac.catch_up();
    phone.catch_up();
    for gone in ["tidewater/index.md", PART, "tidewater/media/map.png"] {
        assert!(!phone.root.join(gone).exists(), "{gone}");
    }
    let deleted = phone.engine.cloud_deleted_trees()?;
    let deleted: Vec<&str> = deleted.iter().map(|tree| tree.folder.as_str()).collect();
    assert_eq!(deleted, ["tidewater"]);
    phone.engine.recover_tree("tidewater")?;
    phone.catch_up();
    mac.catch_up();
    whole_again(&mac).and_then(|()| whole_again(&phone))
}

#[test]
fn e128_a_new_device_brings_the_trees_the_voice_the_practice_the_log_and_the_history() -> Test {
    let (_remote, mac, phone) = pair()?;
    for path in [
        "vivarium.yml",
        PART,
        NORA,
        "voice/index.md",
        "practice/practice-log.md",
        "tidewater/.vivarium/decisions.jsonl",
    ] {
        assert_eq!(phone.read(path)?, mac.read(path)?, "{path}");
    }
    assert!(!phone.root.join("redes").exists());
    assert_eq!(phone.state(), CloudState::UpToDate);
    assert!(
        !phone.root.join(".git/shallow").exists(),
        "the history came too"
    );
    assert_eq!(phone.versions_of(PART)?, mac.versions_of(PART)?);
    assert_eq!(phone.status().pending, 0);
    git(&phone.root, &["fsck", "--connectivity-only"])?;
    Ok(())
}

fn cut_after_the_list(root: &Path, remote: &Remote) -> Test {
    let copy = cloud::Copy {
        address: remote.address(),
        auth: None,
        github: None,
    };
    if is_phone("iPad") {
        store::use_phone_side(root);
    }
    cloud::begin_download(root, copy, "iPad")?
        .list()
        .map_err(|error| format!("{error:?}"))?;
    Ok(())
}

fn arrived(root: &Path, path: &str, text: &str) -> Test {
    assert_eq!(fs::read_to_string(root.join(path))?, text);
    Ok(())
}

#[test]
fn e128_a_download_that_was_cut_goes_on_without_writing_over_what_arrived() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let folder = tempfile::tempdir()?;
    let root = fs::canonicalize(folder.path())?.join("Space");
    // Cut after the list of files, with one of them already written and then written in.
    cut_after_the_list(&root, &remote)
        .and_then(|()| write(&root, PART, "What she wrote while it was coming.\n"))?;
    let (engine, _events) = engine("iPad")?;
    let mut asked = request(&remote.address(), "iPad");
    asked.folder = Some(root.to_string_lossy().into_owned());
    let told = engine.bring_cloud_space(&asked);
    assert!(matches!(told, CloudOutcome::Done { .. }), "{told:?}");
    assert_eq!(
        fs::read_to_string(root.join(PART))?,
        "What she wrote while it was coming.\n"
    );
    arrived(&root, NORA, NORA_BEFORE)?;
    let again = engine.bring_cloud_space(&asked);
    assert!(
        matches!(
            again,
            CloudOutcome::Refused {
                why: CloudRefusal::FolderTaken
            }
        ),
        "{again:?}"
    );
    Ok(())
}

/// A download cut once the space's own file had arrived: from then on it is a space the app opens.
fn half_brought(root: &Path, remote: &Remote, mac: &Device) -> Test {
    cut_after_the_list(root, remote)?;
    write(root, "vivarium.yml", &mac.read("vivarium.yml")?)
}

fn opened_half(started_here: bool) -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let folder = tempfile::tempdir()?;
    let root = fs::canonicalize(folder.path())?.join("Space");
    half_brought(&root, &remote, &mac)?;
    let (engine, _events) = engine("iPad")?;
    engine.open_space(&root);
    if started_here {
        let copy = cloud::Copy {
            address: remote.address(),
            auth: None,
            github: None,
        };
        engine.note_copy(&root, &copy);
    }
    engine.cloud_tick();
    assert_eq!(root.join(PART).exists(), started_here);
    Ok(())
}

#[test]
fn e128_a_download_that_was_cut_goes_on_by_itself_when_this_installation_started_it() -> Test {
    opened_half(true).and_then(|()| opened_half(false))
}

#[test]
fn e128_a_download_is_not_taken_up_from_another_address() -> Test {
    let (remote, mac, _phone) = pair()?;
    let other = Remote::new()?;
    let second = Device::with_a_space("Mac")?;
    second.connect(&other)?;
    let folder = tempfile::tempdir()?;
    let root = fs::canonicalize(folder.path())?.join("Space");
    half_brought(&root, &remote, &mac)?;
    let (engine, _events) = engine("iPad")?;
    let mut asked = request(&other.address(), "iPad");
    asked.folder = Some(root.to_string_lossy().into_owned());
    let told = engine.bring_cloud_space(&asked);
    assert!(
        matches!(
            told,
            CloudOutcome::Refused {
                why: CloudRefusal::FolderTaken
            }
        ),
        "{told:?}"
    );
    assert!(!root.join(PART).exists());
    Ok(())
}

#[test]
fn e116_a_folder_s_own_word_of_a_copy_is_not_obeyed() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let before = remote.head()?;
    // The same folder, opened by an installation that never connected it.
    let (engine, _events) = engine("iPad")?;
    engine.open_space(&mac.root);
    mac.write(PART, &BEFORE.replace("came in", "went out"))?;
    engine.cloud_catch_up();
    engine.cloud_tick();
    assert_eq!(engine.cloud_status().state, CloudState::NotConnected);
    assert_eq!(remote.head()?, before);
    Ok(())
}

#[test]
fn e116_a_setting_of_the_folder_that_turns_the_address_elsewhere_stops_the_talk() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let elsewhere = Remote::new()?;
    let key = format!("url.{}.insteadOf", elsewhere.address());
    git(&mac.root, &["config", &key, &remote.address()])?;
    let before = remote.head()?;
    mac.change(PART, "came in", "went out")?;
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::Failed);
    assert!(elsewhere.head().is_err(), "it went elsewhere");
    assert_eq!(remote.head()?, before);
    Ok(())
}

/// Old versions whose paths git would quote, in folders that stay out.
fn with_quoted_paths() -> Made<Device> {
    let mac = Device::with_a_space("Mac")?;
    for path in ["redes/a\"b.md", "marca/c\\d.md"] {
        mac.write(path, "Not for the copy.\n")?;
        git(&mac.root, &["add", path])?;
    }
    let commit = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-qm",
        "old",
    ];
    git(&mac.root, &commit)?;
    Ok(mac)
}

#[test]
fn e116_a_path_with_a_quote_or_a_backslash_stays_out_too() -> Test {
    let remote = Remote::new()?;
    let mac = with_quoted_paths()?;
    mac.connect(&remote)?;
    assert_eq!(mac.state(), CloudState::UpToDate);
    let ever = remote.every_path_ever()?;
    assert!(
        !ever.contains("redes/") && !ever.contains("marca/"),
        "{ever}"
    );
    Ok(())
}

const FILM: &str = "tidewater/media/film.mov";

/// A space whose own old version holds a file too big and a folder that stays out, as a space with history of its own may.
fn with_old_history() -> Made<(Device, String)> {
    let mac = Device::with_a_space("Mac")?;
    mac.write(FILM, &"x".repeat(70_000))?;
    for args in [
        &["add", FILM, "redes/plan.md"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "old",
        ],
    ] {
        git(&mac.root, args)?;
    }
    let local = git(&mac.root, &["rev-parse", "HEAD"])?;
    Ok((mac, local))
}

fn nothing_left_out_went(remote: &Remote) -> Test {
    assert!(remote.files()?.iter().any(|file| file == PART));
    let ever = remote.every_path_ever()?;
    assert!(
        !ever.contains("film.mov") && !ever.contains("redes/"),
        "{ever}"
    );
    Ok(())
}

fn the_same_part(mac: &Device, phone: &Device) -> Test {
    assert_eq!(mac.read(PART)?, phone.read(PART)?);
    assert!(mac.status().questions.is_empty());
    assert!(mac.root.join(FILM).exists() && !phone.root.join(FILM).exists());
    Ok(())
}

#[test]
fn e129_a_file_too_big_stays_here_even_when_an_old_version_holds_it() -> Test {
    let remote = Remote::new()?;
    let (mac, local) = with_old_history()?;
    mac.connect(&remote)?;
    assert_eq!(mac.state(), CloudState::UpToDate);
    let big = CloudFile {
        path: FILM.to_owned(),
        bytes: 70_000,
        why: CloudLeftWhy::TooBig,
    };
    assert_eq!(mac.status().left_out, [big]);
    nothing_left_out_went(&remote)?;
    // Her own history is as it was.
    git(
        &mac.root,
        &["merge-base", "--is-ancestor", local.trim(), "HEAD"],
    )?;
    // And two devices still meet over it.
    let phone = Device::brought("iPhone", &remote)?;
    phone.change(PART, "came in", "went out")?;
    phone.catch_up();
    mac.change(PART, "The lamp stayed off.", "The lamp came on.")?;
    mac.catch_up();
    phone.catch_up();
    the_same_part(&mac, &phone)?;
    nothing_left_out_went(&remote)
}

#[test]
fn e130_a_copy_that_is_gone_is_said_and_the_space_stays_whole() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let address = remote.address();
    drop(remote);
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::Gone);
    assert_eq!(mac.read(PART)?, BEFORE);
    // An empty repository in its place is not filled by itself either.
    fs::create_dir_all(&address)?;
    git(Path::new(&address), &["init", "--quiet", "--bare", "."])?;
    mac.engine.cloud_upload();
    assert_eq!(mac.state(), CloudState::Gone);
    fs::remove_dir_all(&address)?;
    Ok(())
}

fn kept_what_she_has(device: &Device) -> Test {
    assert!(device.read(PART)?.contains("went out"));
    assert!(!device.engine.cloud_changes()?.is_empty(), "the list stays");
    Ok(())
}

fn connects_again(mac: &Device, remote: &Remote, before: &str) -> Test {
    mac.connect(remote)?;
    assert_eq!(mac.state(), CloudState::UpToDate);
    assert_ne!(remote.head()?, before);
    Ok(())
}

#[test]
fn e131_disconnecting_stops_and_deletes_nothing() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let before = remote.head()?;
    mac.engine.disconnect_cloud()?;
    assert_eq!(mac.state(), CloudState::NotConnected);
    mac.change(PART, "came in", "went out")?;
    mac.catch_up();
    assert_eq!(remote.head()?, before);
    kept_what_she_has(&mac)?;
    connects_again(&mac, &remote, &before)
}

#[test]
fn e132_two_devices_pass_changes_with_the_first_one_away() -> Test {
    let (remote, _mac, phone) = pair()?;
    let pad = Device::brought("iPad", &remote)?;
    phone.change(PART, "came in", "went out")?;
    phone.catch_up();
    pad.catch_up();
    assert!(pad.read(PART)?.contains("went out"));
    Ok(())
}

mod both_ways;
#[path = "cloud_tests/github.rs"]
mod github;
mod hostile;
mod probes;
mod random;
mod review;
mod second_read;
mod stopping;
mod travelled;
mod two_versions;
mod wide;

#[test]
fn e129_a_name_git_cannot_be_told_and_a_link_stay_here_and_are_said() -> Test {
    let (_remote, mac, _phone) = pair()?;
    let odd = "tidewater/notebook/notes/two\nlines.md";
    mac.write(odd, "Words.\n")?;
    let quoted = "\"quoted\"/notes.md";
    mac.write(quoted, "Words.\n")?;
    std::os::unix::fs::symlink("index.md", mac.root.join("tidewater/elsewhere.md"))?;
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::UpToDate);
    let mut left: Vec<_> = mac
        .status()
        .left_out
        .into_iter()
        .map(|file| (file.path, file.why))
        .collect();
    left.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        left,
        [
            ("tidewater/elsewhere.md".to_owned(), CloudLeftWhy::Link),
            (odd.to_owned(), CloudLeftWhy::Name),
        ]
    );
    assert!(
        git(&mac.root, &["ls-files", "-z"])?.contains(quoted),
        "a quote is a name like any other"
    );
    Ok(())
}

/// Whether the newest change of the list still waits to go up, and what it says it did to the text.
fn newest(device: &Device) -> Made<(bool, Option<SummaryKind>)> {
    let days = device.engine.cloud_changes()?;
    let change = days.first().and_then(|day| day.changes.first());
    let change = change.ok_or("no change")?;
    let file = change.files.iter().find(|file| file.path == PART);
    let summary = file.and_then(|file| file.summary).map(|told| told.what);
    Ok((change.waiting, summary))
}

#[test]
fn e122_e126_what_waits_says_so_and_each_change_says_what_it_did() -> Test {
    let (_remote, mac, phone) = pair()?;
    mac.write(PART, &BEFORE.replace("\n\nThe lamp stayed off.", ""))?;
    mac.engine
        .record_for_the_copy(&mac.root)
        .ok_or("not recorded")?;
    assert_eq!(newest(&mac)?, (true, Some(SummaryKind::FewerParagraphs)));
    mac.catch_up();
    assert_eq!(newest(&mac)?, (false, Some(SummaryKind::FewerParagraphs)));
    // The other device says the same of its own.
    phone.catch_up();
    phone.write(PART, BEFORE)?;
    phone
        .engine
        .record_for_the_copy(&phone.root)
        .ok_or("not recorded")?;
    assert_eq!(newest(&phone)?, (true, Some(SummaryKind::NewParagraphs)));
    phone.catch_up();
    assert_eq!(newest(&phone)?, (false, Some(SummaryKind::NewParagraphs)));
    Ok(())
}

#[test]
fn e123_e126_a_joined_text_says_what_each_device_brought() -> Test {
    let (_remote, mac, phone) = pair()?;
    phone.change(PART, "The lamp stayed off.", "The lamp came on.")?;
    phone.catch_up();
    mac.change(PART, "The tide came in.", "The tide went out.")?;
    mac.catch_up();
    let days = mac.engine.cloud_changes()?;
    let (id, joined) = days
        .iter()
        .flat_map(|day| &day.changes)
        .flat_map(|change| change.files.iter().map(move |file| (&change.id, file)))
        .find(|(_, file)| !file.joined.is_empty())
        .map(|(id, file)| (id.clone(), file.joined.clone()))
        .ok_or("no join listed")?;
    let brought: Vec<_> = joined
        .iter()
        .map(|one| (one.device.as_deref(), one.count))
        .collect();
    assert_eq!(brought, [(Some("iPhone"), 1), (None, 1)]);
    let detail = mac.engine.cloud_change(&id, PART)?;
    let told: Vec<_> = detail
        .joined
        .iter()
        .map(|one| (one.device.as_deref(), one.text.as_str()))
        .collect();
    assert_eq!(
        told,
        [
            (None, "The tide went out."),
            (Some("iPhone"), "The lamp came on."),
        ]
    );
    // The other device says the same, from its side.
    phone.catch_up();
    let there: Vec<_> = phone
        .engine
        .cloud_changes()?
        .into_iter()
        .flat_map(|day| day.changes)
        .flat_map(|change| change.files)
        .flat_map(|file| file.joined)
        .map(|one| (one.device, one.count))
        .collect();
    assert_eq!(there, [(Some("Mac".to_owned()), 1), (None, 1)]);
    Ok(())
}

mod phone_bring;

/// Runs each scenario again with some of its devices as phones.
macro_rules! on_phones {
    ($phones:path: $($scenario:ident,)*) => {
        $(
            #[test]
            fn $scenario() -> Test {
                PHONES.set($phones);
                super::$scenario()
            }
        )*
    };
}

/// The scenarios of the copy, every device a phone.
mod on_phones_only {
    use super::*;

    on_phones!(
        Phones::All:
        e116_connecting_uploads_the_space_and_what_stays_out_stays,
        e117_in_another_place_the_key_is_kept_and_never_written_in_the_space,
        e117_a_repository_with_other_things_is_left_alone,
        e117_a_copy_that_is_already_there_is_asked_about_first,
        e118_an_address_that_cannot_be_entered_says_why_and_uploads_nothing,
        e119_a_space_inside_icloud_is_not_connected_until_it_is_moved,
        e120_a_new_version_goes_up_by_itself,
        e121_what_was_written_on_another_device_arrives_without_a_notice_of_outside_changes,
        e122_without_a_connection_versions_wait_and_go_up_when_it_returns,
        e123_changes_to_different_passages_and_properties_join_and_nothing_is_asked,
        e124_one_passage_changed_twice_is_asked_and_the_other_version_stays_listed,
        e124_she_may_keep_both_or_this_one,
        e125_deleted_on_one_device_and_changed_on_another_stays_until_she_answers,
        e126_a_change_says_what_it_added_and_removed_and_each_device_when_it_caught_up,
        e127_e79_a_deleted_tree_leaves_every_device_and_comes_back_whole,
        e128_a_new_device_brings_the_trees_the_voice_the_practice_the_log_and_the_history,
        e128_a_download_that_was_cut_goes_on_without_writing_over_what_arrived,
        e128_a_download_that_was_cut_goes_on_by_itself_when_this_installation_started_it,
        e128_a_download_is_not_taken_up_from_another_address,
        e116_a_folder_s_own_word_of_a_copy_is_not_obeyed,
        e116_a_setting_of_the_folder_that_turns_the_address_elsewhere_stops_the_talk,
        e116_a_path_with_a_quote_or_a_backslash_stays_out_too,
        e129_a_file_too_big_stays_here_even_when_an_old_version_holds_it,
        e130_a_copy_that_is_gone_is_said_and_the_space_stays_whole,
        e131_disconnecting_stops_and_deletes_nothing,
        e132_two_devices_pass_changes_with_the_first_one_away,
        e129_a_name_git_cannot_be_told_and_a_link_stay_here_and_are_said,
        e122_e126_what_waits_says_so_and_each_change_says_what_it_did,
        e123_e126_a_joined_text_says_what_each_device_brought,
        e129_a_file_under_too_many_folders_stays_here_and_is_said,
    );
}

/// The scenarios of the copy, one computer and the phones on the same copy.
mod a_computer_and_a_phone {
    use super::*;

    on_phones!(
        Phones::Named:
        e116_connecting_uploads_the_space_and_what_stays_out_stays,
        e117_in_another_place_the_key_is_kept_and_never_written_in_the_space,
        e117_a_repository_with_other_things_is_left_alone,
        e117_a_copy_that_is_already_there_is_asked_about_first,
        e118_an_address_that_cannot_be_entered_says_why_and_uploads_nothing,
        e119_a_space_inside_icloud_is_not_connected_until_it_is_moved,
        e120_a_new_version_goes_up_by_itself,
        e121_what_was_written_on_another_device_arrives_without_a_notice_of_outside_changes,
        e122_without_a_connection_versions_wait_and_go_up_when_it_returns,
        e123_changes_to_different_passages_and_properties_join_and_nothing_is_asked,
        e124_one_passage_changed_twice_is_asked_and_the_other_version_stays_listed,
        e124_she_may_keep_both_or_this_one,
        e125_deleted_on_one_device_and_changed_on_another_stays_until_she_answers,
        e126_a_change_says_what_it_added_and_removed_and_each_device_when_it_caught_up,
        e127_e79_a_deleted_tree_leaves_every_device_and_comes_back_whole,
        e128_a_new_device_brings_the_trees_the_voice_the_practice_the_log_and_the_history,
        e128_a_download_that_was_cut_goes_on_without_writing_over_what_arrived,
        e128_a_download_that_was_cut_goes_on_by_itself_when_this_installation_started_it,
        e128_a_download_is_not_taken_up_from_another_address,
        e116_a_folder_s_own_word_of_a_copy_is_not_obeyed,
        e116_a_setting_of_the_folder_that_turns_the_address_elsewhere_stops_the_talk,
        e116_a_path_with_a_quote_or_a_backslash_stays_out_too,
        e129_a_file_too_big_stays_here_even_when_an_old_version_holds_it,
        e130_a_copy_that_is_gone_is_said_and_the_space_stays_whole,
        e131_disconnecting_stops_and_deletes_nothing,
        e132_two_devices_pass_changes_with_the_first_one_away,
        e129_a_name_git_cannot_be_told_and_a_link_stay_here_and_are_said,
        e122_e126_what_waits_says_so_and_each_change_says_what_it_did,
        e123_e126_a_joined_text_says_what_each_device_brought,
        e129_a_file_under_too_many_folders_stays_here_and_is_said,
    );
}

#[test]
fn e128_e163_the_material_reaches_a_second_device_and_comes_back_with_its_tree() -> Test {
    let (_remote, mac, phone) = pair()?;
    let id = mac.engine.add_material_file(
        "tidewater",
        "faro.srt",
        b"1\n00:00:05,000 --> 00:00:08,000\nNora: La marea.\n",
        None,
    )?;
    let note = format!("tidewater/{id}");
    let kept = note.replace(".md", ".assets");
    let original = format!(
        "{kept}/{}",
        kept.rsplit('/')
            .next()
            .ok_or("no name")?
            .replace(".assets", ".srt")
    );
    the_same_on_both(&mac, &phone, &[&note, &original])?;
    back_with_its_tree(&mac, &phone, &note, &original)?;
    mac.engine.remove_material("tidewater", &id)?;
    gone_from_both(&mac, &phone, &note, &original);
    mac.engine.restore_material("tidewater", &id)?;
    the_same_on_both(&mac, &phone, &[&note, &original])
}

fn back_with_its_tree(mac: &Device, phone: &Device, note: &str, original: &str) -> Test {
    trash(mac)?;
    mac.catch_up();
    phone.catch_up();
    assert!(!phone.root.join(note).exists());
    phone.engine.recover_tree("tidewater")?;
    phone.catch_up();
    mac.catch_up();
    assert_eq!(mac.read(original)?, phone.read(original)?);
    Ok(())
}

fn gone_from_both(mac: &Device, phone: &Device, note: &str, original: &str) {
    mac.catch_up();
    phone.catch_up();
    assert!(!phone.root.join(note).exists() && !phone.root.join(original).exists());
    assert!(!phone.root.join("tidewater/.vivarium/removed").exists());
}

fn the_same_on_both(mac: &Device, phone: &Device, paths: &[&String]) -> Test {
    mac.catch_up();
    phone.catch_up();
    for path in paths {
        assert_eq!(phone.read(path)?, mac.read(path)?, "{path}");
    }
    Ok(())
}

const OLD_ROOT: &str =
    "---\ntype: Character\ntitle: Nora\nx-vivarium-role: Vigía\n---\n\nNora mira el agua.\n";
const NEW_ROOT: &str = "---\ntype: Character\ntitle: Nora\nx-vivarium-properties:\n  - name: Papel\n    holds: text\n    values:\n      - value: Vigía\n---\n\nNora mira el agua.\n";

#[test]
fn a_root_turned_on_another_device_keeps_its_version_here_before_it_lands() -> Test {
    let (_remote, mac, phone) = pair()?;
    let path = "tidewater/roots/characters/turned.md";
    mac.write(path, OLD_ROOT)?;
    mac.engine.version(super::Moment::Now);
    mac.catch_up();
    phone.catch_up();
    phone.write(path, NEW_ROOT)?;
    phone.catch_up();
    mac.catch_up();
    assert_eq!(mac.read(path)?, NEW_ROOT);
    let named = git(&mac.root, &["log", "--all", "--format=%H %s"])?;
    let commit = named
        .lines()
        .find(|line| line.ends_with("Antes de convertir al formato nuevo"))
        .and_then(|line| line.split(' ').next())
        .ok_or("no version before")?;
    let held = git(&mac.root, &["show", &format!("{commit}:{path}")])?;
    assert_eq!(held.trim_end(), OLD_ROOT.trim_end());
    Ok(())
}

#[test]
fn e129_a_file_under_too_many_folders_stays_here_and_is_said() -> Test {
    let (remote, mac, _phone) = pair()?;
    let deep = format!("tidewater/{}far.md", "d/".repeat(33));
    mac.write(&deep, "Words.\n")?;
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::UpToDate);
    let left: Vec<_> = mac
        .status()
        .left_out
        .into_iter()
        .map(|file| (file.path, file.why))
        .collect();
    assert_eq!(left, [(deep.clone(), CloudLeftWhy::Deep)]);
    assert!(!remote.files()?.contains(&deep));
    Ok(())
}
