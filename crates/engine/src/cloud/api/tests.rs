//! The copy in the cloud, with a bare repository in a temporary folder as the copy and two spaces as two devices. Nothing here
//! reaches the network, a real service or anybody's key.

mod bringing;
mod connecting;
mod deleting;
mod ending;
mod joining;
mod passing;
mod staying;
mod telling;

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use bringing::*;
use connecting::*;
use deleting::*;
use ending::*;
use joining::*;
use passing::*;
use staying::*;
use telling::*;

use crate::base::locks::lock;
use crate::cloud::api::CloudKeys;
use crate::cloud::event::CloudEvent;
use crate::cloud::payload::{
    CloudAnswer, CloudConnect, CloudFile, CloudOutcome, CloudQuestion, CloudQuestionKind,
    CloudRefusal, CloudState, CloudStatus,
};
use crate::cloud::{self, CloudLeftWhy, FileChangeKind, SummaryKind};
use crate::engine::{Engine, EngineEvent, Services};
use crate::library::space::SpaceChoice;
use crate::store::{self, Moment};
use crate::writing::event::WritingEvent;

type Test = Result<(), Box<dyn Error>>;

type Made<T> = Result<T, Box<dyn Error>>;

const PART: &str = "tidewater/branches/part-1.md";

const NORA: &str = "tidewater/roots/characters/nora.md";

const LOG: &str = "tidewater/.vivarium/decisions.jsonl";

const BEFORE: &str = "---\ntype: part\n---\n\nThe tide came in.\n\nNora waited by the door.\n\nThe lamp stayed off.\n";

const EMPTY_SPACE: &str = "vivarium: 1\nkind: author-space\n";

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

/// What an app that only keeps keys hands the engine.
fn keeping(keys: Arc<dyn CloudKeys>) -> Services {
    Services {
        keys: Some(keys),
        ..Services::default()
    }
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
        let root = parent.join("Space");
        if is_phone(name) {
            // The phone's app makes the folder with its mark, and the engine is opened on it.
            write(&root, "vivarium.yml", EMPTY_SPACE)?;
            engine.open_space(&root);
        } else {
            engine.choose_space(SpaceChoice {
                folder: parent.to_string_lossy().into_owned(),
                name: Some("Space".to_owned()),
                versions: true,
            })?;
        }
        assert_eq!(
            store::cloud_git(&root).on_phone(),
            is_phone(name),
            "whose git {name} runs"
        );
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
        let copy = crate::store::remote::Copy {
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

/// Has the copy take nothing while the file this gives back is there.
fn hold(remote: &Remote) -> Made<PathBuf> {
    let held = remote.0.path().join("held");
    let hook = remote.0.path().join("hooks/pre-receive");
    fs::create_dir_all(hook.parent().ok_or("no folder")?)?;
    fs::write(&held, "")?;
    fs::write(&hook, "#!/bin/sh\nwhile [ -f held ]; do sleep 0.05; done\n")?;
    Command::new("chmod").arg("+x").arg(&hook).status()?;
    Ok(held)
}

fn opened(space: &Path) -> Made<(Engine, mpsc::Receiver<EngineEvent>)> {
    let (engine, events) = engine("Mac")?;
    engine.open_space(space);
    engine.start_versions()?;
    Ok((engine, events))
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
    assert!(question.mine_at.is_some_and(|at| at > 0), "{question:?}");
    mac.engine
        .answer_cloud_question(&question.id, CloudAnswer::Remove)?;
    mac.catch_up();
    phone.catch_up();
    assert!(!mac.root.join(PART).exists() && !phone.root.join(PART).exists());
    Ok(())
}

fn trash(device: &Device) -> Test {
    let bin = tempfile::tempdir()?;
    let went = fs::canonicalize(bin.path())?.join("tidewater");
    device.engine.hand_services(Services {
        trash: Some(Box::new(move |folder| {
            fs::rename(folder, &went)?;
            Ok(went.clone())
        })),
        ..Services::default()
    });
    device.engine.trash_tree("tidewater")?;
    Ok(())
}

/// What each row of the list of changes calls the file at `path`, the newest first.
fn called(device: &Device, path: &str) -> Made<Vec<String>> {
    let days = device.engine.cloud_changes()?;
    let files = days
        .iter()
        .flat_map(|day| &day.changes)
        .flat_map(|change| &change.files);
    Ok(files
        .filter(|file| file.path == path)
        .filter_map(|file| file.title.clone())
        .collect())
}

fn cut_after_the_list(root: &Path, remote: &Remote) -> Test {
    let copy = crate::store::remote::Copy {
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

/// A download cut once the space's own file had arrived: from then on it is a space the app opens.
fn half_brought(root: &Path, remote: &Remote, mac: &Device) -> Test {
    cut_after_the_list(root, remote)?;
    write(root, "vivarium.yml", &mac.read("vivarium.yml")?)
}

mod both_ways;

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

/// Whether the newest change of the list still waits to go up, and what it says it did to the text.
fn newest(device: &Device) -> Made<(bool, Option<SummaryKind>)> {
    let days = device.engine.cloud_changes()?;
    let change = days.first().and_then(|day| day.changes.first());
    let change = change.ok_or("no change")?;
    let file = change.files.iter().find(|file| file.path == PART);
    let summary = file.and_then(|file| file.summary).map(|told| told.what);
    Ok((change.waiting, summary))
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
        e126_a_change_and_a_deleted_tree_say_their_titles,
        e127_e79_a_deleted_tree_leaves_every_device_and_comes_back_whole,
        e128_a_new_device_brings_the_trees_the_voice_the_practice_the_log_and_the_history,
        e128_a_download_that_was_cut_goes_on_without_writing_over_what_arrived,
        e128_a_download_that_was_cut_goes_on_by_itself_when_this_installation_started_it,
        e128_a_download_is_not_taken_up_from_another_address,
        e116_a_folder_s_own_word_of_a_copy_is_not_obeyed,
        e116_a_setting_of_the_folder_never_turns_the_talk_elsewhere,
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
        e126_a_change_and_a_deleted_tree_say_their_titles,
        e127_e79_a_deleted_tree_leaves_every_device_and_comes_back_whole,
        e128_a_new_device_brings_the_trees_the_voice_the_practice_the_log_and_the_history,
        e128_a_download_that_was_cut_goes_on_without_writing_over_what_arrived,
        e128_a_download_that_was_cut_goes_on_by_itself_when_this_installation_started_it,
        e128_a_download_is_not_taken_up_from_another_address,
        e116_a_folder_s_own_word_of_a_copy_is_not_obeyed,
        e116_a_setting_of_the_folder_never_turns_the_talk_elsewhere,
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
