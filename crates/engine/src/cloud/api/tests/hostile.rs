//! A copy somebody else wrote to: nothing of it is written outside the space or into what git obeys, nothing of it is run, and
//! the app goes on.

use std::io::Write as _;
use std::process::Stdio;

use super::*;
use crate::cloud::api::arriving::LOOKS_LEFT;
use crate::cloud::payload::{CloudAnswer, CloudFile, CloudOutcome, CloudRefusal, CloudState};
use crate::cloud::{Question, QuestionKind};
use crate::engine::Engine;

/// Runs git in the copy with `input` fed to it.
fn fed(folder: &Path, args: &[&str], input: &[u8]) -> Made<String> {
    let mut child = Command::new("git")
        .args(args)
        .current_dir(folder)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child.stdin.take().ok_or("no stdin")?.write_all(input)?;
    let out = child.wait_with_output()?;
    if !out.status.success() {
        return Err("git refused it".into());
    }
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}

/// A version of the copy with these entries at its root, beside what it held: each with its mode, its kind, its name and what it
/// holds.
fn plant(remote: &Remote, entries: &[(&str, &str, &str, Vec<u8>)]) -> Test {
    let at = remote.0.path();
    let mut listed = git(at, &["ls-tree", "-z", "main"])?.into_bytes();
    for (mode, kind, name, holds) in entries {
        let id = object(at, kind, holds)?;
        listed.extend(format!("{mode} {kind} {id}\t{name}\0").into_bytes());
    }
    let tree = fed(at, &["mktree", "-z"], &listed)?;
    put_on_main(at, &tree)
}

/// The id of an object of this kind that holds these bytes, or of one that stands for it.
fn object(at: &Path, kind: &str, holds: &[u8]) -> Made<String> {
    if !matches!(kind, "blob" | "tree") {
        return Ok(git(at, &["rev-parse", "main"])?.trim().to_owned());
    }
    let id = fed(at, &["hash-object", "-w", "--stdin"], holds)?;
    if kind == "blob" {
        return Ok(id);
    }
    let inside = format!("100644 blob {id}\tconfig\0");
    fed(at, &["mktree", "-z"], inside.as_bytes())
}

/// Makes `tree` the newest version of the copy.
fn put_on_main(at: &Path, tree: &str) -> Test {
    let who = ["-c", "user.name=Other", "-c", "user.email=other@localhost"];
    let args = ["commit-tree", tree, "-p", "main", "-m", "other"];
    let commit = git(at, &[&who[..], &args].concat())?;
    git(at, &["update-ref", "refs/heads/main", commit.trim()])?;
    Ok(())
}

/// Puts a file in the copy as no device of hers could, under a path none of them may be able to write.
fn put_in_the_copy(remote: &Remote, path: &str, holds: &[u8]) -> Test {
    let at = remote.0.path();
    let blob = fed(at, &["hash-object", "-w", "--stdin"], holds)?;
    let folder = tempfile::tempdir()?;
    let index = folder.path().join("index");
    let indexed = |args: &[&str], input: &str| indexed(at, &index, args, input);
    indexed(&["read-tree", "main"], "")?;
    let entry = format!("100644 blob {blob}\t{path}\n");
    indexed(&["update-index", "--index-info"], &entry)?;
    let tree = indexed(&["write-tree"], "")?;
    put_on_main(at, &tree)
}

/// Runs git on an index of its own.
fn indexed(at: &Path, index: &Path, args: &[&str], input: &str) -> Made<String> {
    let mut child = Command::new("git")
        .args(args)
        .current_dir(at)
        .env("GIT_INDEX_FILE", index)
        .env("GIT_DIR", at)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("no stdin")?
        .write_all(input.as_bytes())?;
    Ok(String::from_utf8(child.wait_with_output()?.stdout)?
        .trim()
        .to_owned())
}

fn names(folder: &Path) -> Made<Vec<String>> {
    let mut found: Vec<String> = fs::read_dir(folder)?
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect::<io::Result<_>>()?;
    found.sort();
    Ok(found)
}

/// What must hold whatever the copy says.
fn untouched(device: &Device) -> Test {
    let around = device.root.parent().ok_or("no parent")?;
    assert_eq!(names(around)?, ["Space"], "{}", device.name);
    let config = fs::read_to_string(device.root.join(".git/config"))?;
    assert!(!config.contains("planted"), "{config}");
    for path in names(&device.root)? {
        let found = fs::symlink_metadata(device.root.join(&path))?;
        assert!(!found.file_type().is_symlink(), "{path}");
    }
    Ok(())
}

const PLANTED: &[u8] = b"[core]\n\tfsmonitor = touch planted\n";

#[test]
fn e132_names_that_would_leave_the_space_or_reach_git_are_never_written() -> Test {
    for (mode, kind, name) in [
        ("040000", "tree", ".."),
        ("040000", "tree", ".git"),
        ("040000", "tree", ".GIT"),
        ("040000", "tree", ".git "),
        ("040000", "tree", "git~1"),
        ("100644", "blob", ".."),
        ("120000", "blob", "outside"),
        ("160000", "commit", "inside"),
    ] {
        let (remote, mac, _phone) = pair()?;
        let holds = if mode == "120000" {
            b"/etc".to_vec()
        } else {
            PLANTED.to_vec()
        };
        plant(&remote, &[(mode, kind, name, holds)])?;
        let part = mac.read(PART)?;
        mac.catch_up();
        mac.catch_up();
        untouched(&mac)?;
        assert!(!mac.root.join("planted").exists(), "{name}");
        assert_eq!(mac.read(PART)?, part, "{name}");
        // The app goes on: what she writes is still saved and the screens still answer.
        mac.write("tidewater/notes/after.md", "Written after.\n")?;
        mac.catch_up();
        let _ = mac.status();
    }
    Ok(())
}

/// Names and contents made to hurt: they land as files, or stay in the copy, and nothing stops.
#[test]
fn e132_contents_made_to_hurt_land_as_plain_files_and_the_app_goes_on() -> Test {
    let (remote, mac, _phone) = pair()?;
    let big = vec![b'x'; 8 * 1024 * 1024];
    let files = hurtful(&big);
    let entries: Vec<_> = files
        .iter()
        .map(|(name, holds)| ("100644", "blob", name.as_str(), holds.clone()))
        .collect();
    plant(&remote, &entries)?;
    mac.catch_up();
    untouched(&mac)?;
    assert_eq!(mac.state(), CloudState::UpToDate, "{:?}", mac.status());
    assert_eq!(fs::read(mac.root.join("big.bin"))?, big);
    assert_eq!(mac.read("small-299.md")?, "x\n");
    mac.change(PART, "came in", "went out")?;
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::UpToDate, "{:?}", mac.status());
    assert!(mac.status().left_out.iter().all(|left| left.path != PART));
    assert_brought_the_same(&remote, big.len())
}

/// Files whose contents are made to hurt whatever reads them.
fn hurtful(big: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut laughs = String::from("---\ntitle: &a [x, x, x, x, x, x, x, x, x]\n");
    for (name, of) in [("b", "a"), ("c", "b"), ("d", "c"), ("e", "d"), ("f", "e")] {
        laughs += &format!(
            "{name}: &{name} [*{of}, *{of}, *{of}, *{of}, *{of}, *{of}, *{of}, *{of}, *{of}]\n"
        );
    }
    laughs += "---\nText.\n";
    let (open, close) = ("[".repeat(20_000), "]".repeat(20_000));
    let deep = format!("---\ntitle: {open}{close}\n---\n");
    let nested = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    let mut files = vec![
        (
            "line\nbreak.md".to_owned(),
            b"Named with a break.\n".to_vec(),
        ),
        ("laughs.md".to_owned(), laughs.into_bytes()),
        ("deep.md".to_owned(), deep.into_bytes()),
        ("nested.json".to_owned(), nested.into_bytes()),
        ("big.bin".to_owned(), big.to_vec()),
    ];
    files.extend((0..300).map(|number| (format!("small-{number}.md"), b"x\n".to_vec())));
    files
}

/// A device that brings it all has the same, and what the copy already held is not taken out of it for being over the limit.
fn assert_brought_the_same(remote: &Remote, big: usize) -> Test {
    let other = Device::brought("iPad", remote)?;
    untouched(&other)?;
    assert!(other.read(PART)?.contains("went out"));
    let size = git(remote.0.path(), &["cat-file", "-s", "main:big.bin"])?;
    assert_eq!(size.trim(), big.to_string());
    Ok(())
}

/// A blob the copy and this device's history hold, and its id.
fn published(remote: &Remote, mac: &Device, name: &str, says: &str) -> Made<String> {
    plant(
        remote,
        &[("100644", "blob", name, says.as_bytes().to_vec())],
    )?;
    mac.catch_up();
    Ok(git(&mac.root, &["rev-parse", &format!("HEAD:{name}")])?
        .trim()
        .to_owned())
}

/// A question about two wordings of a file at `path`, as somebody who writes to the copy would make it up.
pub(super) fn forged(remote: &Remote, path: &str, ours: &str, theirs: &str) -> Test {
    let versions = [None, Some(ours.to_owned()), Some(theirs.to_owned())];
    let [base, mine, other] = [&versions[0], &versions[1], &versions[2]];
    let kind = QuestionKind::Passages;
    let id = Question::id_of(path, kind, [base, mine, other]);
    let question = Question {
        id: id.clone(),
        path: path.to_owned(),
        kind,
        asker: Some("Other".to_owned()),
        asker_id: None,
        device: None,
        device_id: None,
        asker_at: 1,
        at: 1,
        base: None,
        ours: mine.clone(),
        theirs: other.clone(),
    };
    let file = format!(".vivarium/questions/{id}.json");
    put_in_the_copy(remote, &file, &serde_json::to_vec(&question)?)
}

/// A file that no version holds: too big for the copy.
fn keep_out_of_versions(device: &Device, path: &str) -> Made<Vec<u8>> {
    let bytes = vec![b'k'; 70 * 1024];
    let file = device.root.join(path);
    fs::create_dir_all(file.parent().ok_or("no parent")?)?;
    fs::write(file, &bytes)?;
    Ok(bytes)
}

/// The turn lands, the local file keeps its bytes, and the next one has nothing left to do.
fn lands_and_rests(mac: &Device, local: &Path, bytes: &[u8], case: &str) -> Test {
    mac.catch_up();
    assert_eq!(
        mac.state(),
        CloudState::UpToDate,
        "{case}: {:?}",
        mac.status()
    );
    assert_eq!(fs::read(local)?, bytes, "{case}");
    let head = git(&mac.root, &["rev-parse", "HEAD"])?;
    mac.catch_up();
    assert_eq!(
        mac.state(),
        CloudState::UpToDate,
        "{case}: {:?}",
        mac.status()
    );
    assert_eq!(git(&mac.root, &["rev-parse", "HEAD"])?, head, "{case}");
    Ok(())
}

fn assert_goes_on(mac: &Device, asked: &str) -> Test {
    mac.change(PART, "came in", "went out")?;
    mac.catch_up();
    let status = mac.status();
    assert_eq!(status.state, CloudState::UpToDate, "{asked}: {status:?}");
    Ok(())
}

fn link_if_asked(mac: &Device, asked: &str) -> Test {
    if asked.contains("linked") {
        std::os::unix::fs::symlink("../outside", mac.root.join("tidewater/linked"))?;
    }
    Ok(())
}

#[test]
fn e132_a_forged_question_about_what_no_version_holds_stops_nothing() -> Test {
    for (local, asked) in [
        ("tidewater/notes/huge.md", "tidewater/notes/huge.md"),
        ("tidewater/notes/huge.md", "tidewater/notes/HUGE.md"),
        (
            "tidewater/notes/huge.md",
            "tidewater/notes/huge.md/inside.md",
        ),
        ("outside/huge.md", "tidewater/linked/huge.md"),
        ("tidewater/.vivarium/huge.md", "tidewater/.vivarium/huge.md"),
    ] {
        let (remote, mac, _phone) = pair()?;
        let kept = keep_out_of_versions(&mac, local)?;
        link_if_asked(&mac, asked)?;
        let ours = published(&remote, &mac, "one.md", "Alfa.\n")?;
        let theirs = published(&remote, &mac, "two.md", "Beta.\n")?;
        forged(&remote, asked, &ours, &theirs)?;
        lands_and_rests(&mac, &mac.root.join(local), &kept, asked)?;
        assert_goes_on(&mac, asked)?;
    }
    Ok(())
}

#[test]
fn e132_a_file_that_comes_where_hers_is_in_no_version_goes_beside_it() -> Test {
    for (local, comes, lands) in [
        ("note.md", "note.md", "note-2.md"),
        ("note.md", "NOTE.md", "NOTE-2.md"),
    ] {
        let (remote, mac, _phone) = pair()?;
        let kept = keep_out_of_versions(&mac, local)?;
        plant(
            &remote,
            &[("100644", "blob", comes, b"From the copy.\n".to_vec())],
        )?;
        lands_and_rests(&mac, &mac.root.join(local), &kept, comes)?;
        assert_eq!(mac.read(lands)?, "From the copy.\n", "{comes}");
    }
    Ok(())
}

/// A question that names a file this device holds by a way that is not its own name: the file stays as it is.
#[test]
fn e132_a_forged_question_about_a_held_file_under_another_way_stops_nothing() -> Test {
    for (held, asked) in [
        ("tidewater/notes/part.md", "tidewater/notes/Part.md"),
        (
            "tidewater/notes/caf\u{e9}.md",
            "tidewater/notes/cafe\u{301}.md",
        ),
        ("tidewater/notes/held.md", "tidewater/linked/held.md"),
    ] {
        let (remote, mac, _phone) = pair()?;
        mac.write(held, "Held here.\n")?;
        mac.catch_up();
        if asked.contains("linked") {
            std::os::unix::fs::symlink("notes", mac.root.join("tidewater/linked"))?;
        }
        let ours = published(&remote, &mac, "one.md", "Alfa.\n")?;
        let theirs = published(&remote, &mac, "two.md", "Beta.\n")?;
        forged(&remote, asked, &ours, &theirs)?;
        lands_and_rests(&mac, &mac.root.join(held), b"Held here.\n", asked)?;
    }
    Ok(())
}

/// The phone words it too, and takes the version that is not in the file while a later one is.
fn answered_over_a_later_one(phone: &Device, path: &str) -> Test {
    fs::write(phone.root.join(path), b"\0phone")?;
    phone.catch_up();
    let asked = phone.only_question()?;
    let here = fs::read(phone.root.join(path))?;
    fs::write(phone.root.join(path), b"\0later")?;
    let other = if here == b"\0phone" {
        CloudAnswer::Theirs
    } else {
        CloudAnswer::Mine
    };
    phone.engine.answer_cloud_question(&asked.id, other)?;
    Ok(())
}

fn assert_later_kept(device: &Device, end: &str) -> Test {
    let name = &device.name;
    assert_eq!(device.state(), CloudState::UpToDate, "{end} {name}");
    let kept: Vec<Vec<u8>> = fs::read_dir(device.root.join("tidewater"))?
        .filter_map(|entry| fs::read(entry.ok()?.path()).ok())
        .collect();
    assert!(kept.iter().any(|bytes| bytes == b"\0later"), "{end}");
    Ok(())
}

/// Two devices change one file whose name is as long as a disk takes: the other wording is still kept, under a shorter one.
#[test]
fn e132_files_with_names_as_long_as_a_disk_takes_are_joined_like_any_other() -> Test {
    for end in ["x.md", "\u{e9}.md", "e\u{301}.md"] {
        let name = format!("{}{end}", "a".repeat(255 - end.len()));
        let path = format!("tidewater/{name}");
        let (_remote, mac, phone) = pair()?;
        fs::write(mac.root.join(&path), b"\0base")?;
        mac.catch_up();
        phone.catch_up();
        fs::write(mac.root.join(&path), b"\0mac")?;
        mac.catch_up();
        // A question about a whole file, answered with the one that is not there while a later one is.
        answered_over_a_later_one(&phone, &path)?;
        phone.catch_up();
        mac.catch_up();
        assert_later_kept(&mac, end)?;
        assert_later_kept(&phone, end)?;
    }
    Ok(())
}

/// What no disk here can hold stays in the copy, is told, and is never taken for deleted.
#[test]
fn e132_a_name_the_disk_cannot_hold_stays_in_the_copy_and_stops_nothing() -> Test {
    let long = format!("{}.md", "n".repeat(253));
    let deep = format!(
        "{}end.md",
        "folder-of-fifty-letters-to-make-the-path-too-long/".repeat(20)
    );
    let paths = [long.as_str(), deep.as_str()];
    let (remote, mac, phone) = pair()?;
    for path in paths {
        put_in_the_copy(&remote, path, b"Only in the copy.\n")?;
    }
    // One device behind and one that wrote something meanwhile.
    phone.write("tidewater/notes/mine.md", "Mine.\n")?;
    for device in [&mac, &phone, &mac, &phone] {
        rests(device);
    }
    let brought = Device::brought("iPad", &remote)?;
    rests(&brought);
    for path in paths {
        let held = git(remote.0.path(), &["show", &format!("main:{path}")])?;
        assert_eq!(held, "Only in the copy.\n");
    }
    for device in [&mac, &phone, &brought] {
        assert_told_too_long(device, paths);
    }
    Ok(())
}

fn rests(device: &Device) {
    device.catch_up();
    let status = device.status();
    let name = &device.name;
    assert_eq!(status.state, CloudState::UpToDate, "{name} {status:?}");
}

fn assert_told_too_long(device: &Device, paths: [&str; 2]) {
    let told = device.status().left_out;
    for path in paths {
        let said = |file: &CloudFile| file.path == path && file.why == CloudLeftWhy::TooLong;
        assert!(told.iter().any(said), "{} {told:?}", device.name);
    }
}

/// Her own file whose path is longer than what every device writes: in the space of either, as long as its disk takes it.
fn longer_than_written() -> String {
    format!(
        "{}end.md",
        "a-folder-of-a-name-of-fifty-letters-for-the-path/".repeat(16)
    )
}

/// Has a device's space in a folder whose own path is `long` bytes more.
fn moved(device: &mut Device, under: &Path, long: usize) -> Test {
    let folder = under.join("f".repeat(long));
    device
        .engine
        .move_space_out_of_icloud(folder.to_str().ok_or("no text")?)?;
    device.root = folder;
    Ok(())
}

/// The other device does not write it and says so, and neither the copy nor the writer loses it.
fn assert_left_to_the_copy(remote: &Remote, writer: &Device, other: &Device, long: &str) -> Test {
    assert_eq!(other.state(), CloudState::UpToDate, "{:?}", other.status());
    assert!(!other.root.join(long).exists());
    let told = other.status().left_out;
    assert!(told.iter().any(|file| file.path == long), "{told:?}");
    let held = git(remote.0.path(), &["show", &format!("main:{long}")])?;
    assert_eq!(held, "Hers, far down.\n");
    assert_eq!(writer.read(long)?, "Hers, far down.\n");
    Ok(())
}

#[test]
fn e132_a_path_not_every_device_writes_is_deleted_by_none_wherever_a_space_is() -> Test {
    for writer_is_first in [true, false] {
        written_far_down_stays_everywhere(writer_is_first)?;
    }
    Ok(())
}

fn written_far_down_stays_everywhere(writer_is_first: bool) -> Test {
    let long = longer_than_written();
    let (remote, mac, phone) = pair()?;
    let (mut writer, mut other) = if writer_is_first {
        (mac, phone)
    } else {
        (phone, mac)
    };
    let under = tempfile::tempdir()?;
    let under = fs::canonicalize(under.path())?;
    moved(&mut other, &under, 150)?;
    writer.write(&long, "Hers, far down.\n")?;
    writer.catch_up();
    meet(&other, &writer);
    assert_left_to_the_copy(&remote, &writer, &other, &long)?;
    // To a shorter folder, and then the writer's to a longer one.
    moved(&mut other, &under, 1)?;
    moved(&mut writer, &under, 60)?;
    other.catch_up();
    meet(&other, &writer);
    assert_left_to_the_copy(&remote, &writer, &other, &long)
}

/// What stays out is listed from the turn after the one that brought it.
fn meet(other: &Device, writer: &Device) {
    other.catch_up();
    writer.catch_up();
    other.catch_up();
}

#[test]
fn e132_a_folder_too_far_down_for_a_space_is_said_before_anything_is_written() -> Test {
    let (remote, _mac, _phone) = pair()?;
    let folder = tempfile::tempdir()?;
    let deep = fs::canonicalize(folder.path())?
        .join("d".repeat(200))
        .join("e".repeat(100));
    let (engine, _events) = engine("iPad")?;
    let mut asked = request(&remote.address(), "iPad");
    asked.folder = Some(deep.to_string_lossy().into_owned());
    let outcome = engine.bring_cloud_space(&asked);
    assert!(
        matches!(
            outcome,
            CloudOutcome::Refused {
                why: CloudRefusal::TooDeep
            }
        ),
        "{outcome:?}"
    );
    assert!(!deep.exists());
    Ok(())
}

/// Keys that note every time they are asked or told.
#[derive(Default)]
struct Spy(std::sync::atomic::AtomicUsize);

impl CloudKeys for Spy {
    fn key(&self, _address: &str, _user: &str) -> Option<String> {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Some("kept".to_owned())
    }

    fn keep(&self, _address: &str, _user: &str, _key: &str) -> io::Result<()> {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }

    fn forget(&self, _address: &str, _user: &str) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// A server that only counts who calls.
fn listening() -> Made<(String, std::sync::Arc<std::sync::atomic::AtomicUsize>)> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let address = format!("https://{}/space.git", listener.local_addr()?);
    let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = calls.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            drop(stream);
        }
    });
    Ok((address, calls))
}

/// Opens a folder that says it is half filled, as a space somebody else prepared can, and does everything that could reach out.
fn nothing_goes_for(engine: &Engine, root: &Path, address: &str, github: bool) -> Test {
    let spy = std::sync::Arc::new(Spy::default());
    engine.hand_services(keeping(spy.clone()));
    engine.open_space(root);
    engine.cloud_tick();
    engine.cloud_catch_up();
    engine.cloud_upload();
    let status = engine.cloud_status();
    let shown = (status.address, status.user, status.github, status.cut);
    assert_eq!(shown, (None, None, false, None), "{address}");
    assert_eq!(status.state, CloudState::NotConnected, "{address}");
    let mut typed = request(address, "iPad");
    typed.user = Some("iris".to_owned());
    typed.key = Some("her key".to_owned());
    typed.github = github;
    let told = engine.connect_cloud(&typed)?;
    assert!(
        matches!(told, CloudOutcome::Refused { .. }),
        "{address} {told:?}"
    );
    let asked = spy.0.load(std::sync::atomic::Ordering::SeqCst);
    assert_eq!(asked, 0, "the keys, for {address}");
    Ok(())
}

fn forged_pending(address: &str, user: &str, github: bool) -> Made<(tempfile::TempDir, PathBuf)> {
    let folder = tempfile::tempdir()?;
    let root = fs::canonicalize(folder.path())?.join("Space");
    fs::create_dir_all(&root)?;
    git(&root, &["init", "--quiet", "."])?;
    write(&root, "vivarium.yml", "format: 1\n")?;
    let pending = serde_json::json!(
        {"address": address, "user": user, "github": github, "device": "iPad"}
    );
    write(&root, ".git/vivarium-cloud-bringing", &pending.to_string())?;
    Ok((folder, root))
}

#[test]
fn e131_a_folder_that_says_it_is_half_filled_reaches_nobody() -> Test {
    for github in [false, true] {
        let (address, calls) = listening()?;
        let (_folder, root) = forged_pending(&address, "iris", github)?;
        let (engine, _events) = engine("iPad")?;
        nothing_goes_for(&engine, &root, &address, github)?;
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        assert!(root.join(".git/vivarium-cloud-bringing").exists());
    }
    Ok(())
}

#[test]
fn e131_a_cut_download_made_to_say_another_account_is_not_taken_for_this_one() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let folder = tempfile::tempdir()?;
    let root = fs::canonicalize(folder.path())?.join("Space");
    let (engine, _events) = engine("iPad")?;
    let mut asked = request(&remote.address(), "iPad");
    asked.folder = Some(root.to_string_lossy().into_owned());
    // Cut with the library open, then the folder's own word is changed.
    let cut = (1..200).any(|looks| {
        LOOKS_LEFT.set(Some(looks));
        let _ = engine.bring_cloud_space(&asked);
        LOOKS_LEFT.set(None);
        engine.root().is_ok() && engine.cloud_status().cut.is_some()
    });
    assert!(cut, "never cut with the library open");
    let pending = serde_json::json!(
        {"address": remote.address(), "user": "theo", "github": false, "device": "iPad"}
    );
    write(&root, ".git/vivarium-cloud-bringing", &pending.to_string())?;
    nothing_goes_for(&engine, &root, &remote.address(), false)
}

fn each_reads(devices: &[&Device], path: &str, says: &str) -> Test {
    for device in devices {
        assert_eq!(device.read(path)?, says, "{}", device.name);
    }
    Ok(())
}

fn each_holds(devices: &[&Device], path: &str, says: &str) -> Test {
    for device in devices {
        assert_eq!(device.read(path)?, says, "{}", device.name);
        assert_eq!(device.state(), CloudState::UpToDate, "{}", device.name);
    }
    Ok(())
}

/// The random run's seed 10, in its fewest steps: a device that has not brought a note yet is asked, by a made-up question, about
/// the same name in capitals. Both are one file on its disk.
#[test]
fn e132_a_question_about_a_name_in_capitals_does_not_take_the_note_it_has_not_brought() -> Test {
    let (remote, mac, phone) = pair()?;
    let (note, one, other) = (
        "tidewater/notes/lamp.md",
        "tidewater/notes/one.md",
        "tidewater/notes/two.md",
    );
    phone.write(note, "The lamp is on the sill.\n")?;
    phone.write(one, "Rope.\n")?;
    phone.write(other, "Lantern.\n")?;
    phone.catch_up();
    let id = |path: &str| git(remote.0.path(), &["rev-parse", &format!("main:{path}")]);
    let (ours, theirs) = (id(one)?, id(other)?);
    forged(
        &remote,
        "tidewater/notes/LAMP.MD",
        ours.trim(),
        theirs.trim(),
    )?;
    for device in [&mac, &phone, &mac, &phone] {
        device.catch_up();
    }
    each_holds(&[&mac, &phone], note, "The lamp is on the sill.\n")
}

/// The random run's seed 7: the same, about a name below a note it has not brought. No folder holds a file and one under it.
#[test]
fn e132_a_question_about_a_name_below_a_note_it_has_not_brought_stops_nothing() -> Test {
    for below in [
        "tidewater/notes/lamp.md/below.md",
        "tidewater/notes/LAMP.MD/below.md",
    ] {
        asked_about_while_it_is_new(below)?;
    }
    Ok(())
}

fn asked_about_while_it_is_new(asked: &str) -> Test {
    let (remote, mac, phone) = pair()?;
    let note = "tidewater/notes/lamp.md";
    phone.write(note, "The lamp is on the sill.\n")?;
    phone.write("tidewater/notes/one.md", "Rope.\n")?;
    phone.write("tidewater/notes/two.md", "Lantern.\n")?;
    phone.catch_up();
    let id = |name: &str| {
        let version = format!("main:tidewater/notes/{name}");
        git(remote.0.path(), &["rev-parse", &version])
    };
    forged(&remote, asked, id("one.md")?.trim(), id("two.md")?.trim())?;
    for device in [&mac, &phone, &mac, &phone] {
        device.catch_up();
    }
    each_holds(&[&mac, &phone], note, "The lamp is on the sill.\n")
}

const LAMP: &str = "tidewater/notes/lamp.md";

/// The copy really holds a note and a file below its name, as a volume that tells both apart would: neither stops the rest.
#[test]
fn e132_a_note_and_one_below_its_name_in_the_copy_are_both_kept() -> Test {
    for below in [
        "tidewater/notes/LAMP.MD/below.md",
        "tidewater/notes/Lamp.md/deeper/below.md",
    ] {
        let (remote, mac, phone) = pair()?;
        put_in_the_copy(&remote, LAMP, b"The lamp is on the sill.\n")?;
        put_in_the_copy(&remote, below, b"Rope under it.\n")?;
        both_settle(&mac, &phone, below)?;
        each_reads(&[&mac, &phone], LAMP, "The lamp is on the sill.\n")?;
    }
    Ok(())
}

/// The same, one from each side: she made the note here and the folder of that name there.
#[test]
fn e132_a_note_here_and_a_folder_of_its_name_there_are_both_kept() -> Test {
    for (below, mac_first) in [
        ("tidewater/notes/lamp.md/below.md", true),
        ("tidewater/notes/lamp.md/below.md", false),
        ("tidewater/notes/LAMP.MD/below.md", true),
        ("tidewater/notes/LAMP.MD/below.md", false),
    ] {
        let (_remote, mac, phone) = pair()?;
        mac.write(LAMP, "The lamp is on the sill.\n")?;
        phone.write(below, "Rope under it.\n")?;
        let [first, second] = if mac_first {
            [&mac, &phone]
        } else {
            [&phone, &mac]
        };
        first.catch_up();
        second.catch_up();
        both_settle(&mac, &phone, below)?;
    }
    Ok(())
}

/// Both reach the same settled state, with each text in a file that the space lists and can open.
fn both_settle(mac: &Device, phone: &Device, below: &str) -> Test {
    for device in [mac, phone, mac, phone, mac] {
        device.catch_up();
    }
    for device in [mac, phone] {
        let status = device.status();
        let waits = [CloudState::UpToDate, CloudState::NotBrought].contains(&status.state);
        assert!(waits, "{below}: {} {status:?}", device.name);
        let found = notes_under(&device.root.join("tidewater/notes"))?;
        for says in ["The lamp is on the sill.\n", "Rope under it.\n"] {
            let there = found.iter().any(|text| text == says);
            assert!(there, "{below}: {} has no {says:?} {status:?}", device.name);
        }
    }
    Ok(())
}

fn notes_under(folder: &Path) -> Made<Vec<String>> {
    let mut texts = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            texts.extend(notes_under(&path)?);
        } else {
            texts.push(fs::read_to_string(path)?);
        }
    }
    Ok(texts)
}

/// The listing of `tree` with `holds` at `path` below it, made into a tree.
fn planted(at: &Path, tree: Option<&str>, path: &str, mode: &str, holds: &[u8]) -> Made<String> {
    let mut entries: Vec<String> = match tree {
        Some(tree) => git(at, &["ls-tree", "-z", tree])?
            .split_terminator('\0')
            .map(str::to_owned)
            .collect(),
        None => Vec::new(),
    };
    let (name, below) = path.split_once('/').unwrap_or((path, ""));
    let named = |entry: &String| entry.split_once('\t').is_some_and(|(_, told)| told == name);
    let held = entries.iter().position(named).map(|at| entries.remove(at));
    let entry = if below.is_empty() {
        let id = fed(at, &["hash-object", "-w", "--stdin"], holds)?;
        format!("{mode} blob {id}\t{name}")
    } else {
        let inside = held.as_deref().and_then(|entry| {
            entry
                .split_once(" tree ")?
                .1
                .split_once('\t')
                .map(|(id, _)| id)
        });
        format!(
            "040000 tree {}\t{name}",
            planted(at, inside, below, mode, holds)?
        )
    };
    entries.push(entry);
    let listed: String = entries.iter().map(|entry| format!("{entry}\0")).collect();
    fed(at, &["mktree", "-z"], listed.as_bytes())
}

/// What no copy of hers holds, put in a tree of the copy.
fn plant_in_the_tree(remote: &Remote) -> Test {
    let at = remote.0.path();
    for (path, mode) in [
        ("tidewater/.git/config", "100644"),
        ("tidewater/.vivarium/cache/planted", "100644"),
        ("tidewater/../planted", "100644"),
        ("tidewater/planted-link", "120000"),
    ] {
        let holds: &[u8] = if mode == "120000" { b"/etc" } else { PLANTED };
        let tree = planted(at, Some("main"), path, mode, holds)?;
        put_on_main(at, &tree)?;
    }
    Ok(())
}

fn nothing_planted(device: &Device, tree: &str) -> Test {
    untouched(device)?;
    for path in [".git/config", ".vivarium/cache/planted", "planted-link"] {
        let at = device.root.join(tree).join(path);
        assert!(fs::symlink_metadata(&at).is_err(), "{}", at.display());
    }
    assert!(!device.root.join("planted").exists());
    Ok(())
}

#[test]
fn e132_what_no_copy_holds_is_not_written_when_a_thing_is_kept_whole_or_moved() -> Test {
    planted_and(false)?;
    planted_and(true)
}

/// The tree planted in is deleted here, or renamed here.
fn planted_and(renamed: bool) -> Test {
    let (remote, mac, phone) = pair()?;
    phone.write("tidewater/branches/part-9.md", "Theo rowed out alone.\n")?;
    phone.catch_up();
    plant_in_the_tree(&remote)?;
    renamed_or_deleted(&mac, renamed)?;
    mac.catch_up();
    mac.catch_up();
    let tree = if renamed { "neap" } else { "tidewater" };
    nothing_planted(&mac, tree)?;
    nothing_planted(&mac, "tidewater")?;
    assert_eq!(mac.state(), CloudState::UpToDate, "{:?}", mac.status());
    if !renamed {
        the_rest_is_asked_about(&mac);
    }
    Ok(())
}

fn renamed_or_deleted(mac: &Device, renamed: bool) -> Test {
    if renamed {
        fs::rename(mac.root.join("tidewater"), mac.root.join("neap"))?;
    } else {
        trash(mac)?;
    }
    Ok(())
}

fn the_rest_is_asked_about(mac: &Device) {
    assert!(
        mac.root.join("tidewater/index.md").exists(),
        "the rest is kept"
    );
    assert_eq!(mac.status().questions.len(), 1);
}

/// What this installation remembers of the copy, with one value made to say something else.
fn forge_setting(device: &Device, name: &str, value: &str) -> Test {
    let file = device.root.join(".git/vivarium-cloud.json");
    let mut told: serde_json::Value = serde_json::from_slice(&fs::read(&file)?)?;
    told[name] = serde_json::Value::String(value.to_owned());
    fs::write(file, serde_json::to_vec(&told)?)?;
    Ok(())
}

/// «clean» steered what goes up: whatever it says, the path rule is asked at the moment of sending.
#[test]
fn e131_a_version_said_to_be_clean_is_looked_at_all_the_same() -> Test {
    let (remote, mac, _phone) = pair()?;
    let stays = "redes/planted.md";
    mac.write(stays, "Stays here.\n")?;
    git(&mac.root, &["add", "-f", stays])?;
    let who = ["-c", "user.name=Other", "-c", "user.email=other@localhost"];
    git(
        &mac.root,
        &[&who[..], &["commit", "-qm", "by hand"]].concat(),
    )?;
    let head = git(&mac.root, &["rev-parse", "HEAD"])?;
    forge_setting(&mac, "clean", head.trim())?;
    mac.write("tidewater/notes/after.md", "Written after.\n")?;
    mac.catch_up();
    mac.catch_up();
    let sent = git(
        remote.0.path(),
        &["log", "--all", "--name-only", "--format="],
    )?;
    assert!(
        sent.contains("after.md"),
        "nothing went: {:?}",
        mac.status()
    );
    assert!(!sent.contains("planted"), "{sent}");
    Ok(())
}

/// «since» is an argument of git: only the whole id of a version this one comes after is taken.
#[test]
fn e131_a_since_that_is_no_version_of_hers_is_as_if_it_were_not_there() -> Test {
    let (_remote, mac, _phone) = pair()?;
    mac.change(PART, "came in", "went out")?;
    mac.catch_up();
    let file = mac.root.join(".git/vivarium-cloud.json");
    let told = |mac: &Device| -> Made<String> { Ok(format!("{:?}", mac.engine.cloud_changes()?)) };
    forge_setting(&mac, "since", "")?;
    let without = told(&mac)?;
    for since in ["--all", "HEAD", "--output=planted", "main~1"] {
        forge_setting(&mac, "since", since)?;
        assert_eq!(told(&mac)?, without, "{since}");
    }
    assert!(file.exists() && !mac.root.join("planted").exists());
    Ok(())
}

/// The device's id is part of a ref's name: only what the app makes one of is taken.
#[test]
fn e131_a_device_id_made_to_name_another_ref_names_none() -> Test {
    let (remote, mac, _phone) = pair()?;
    let before = git(remote.0.path(), &["rev-parse", "main"])?;
    forge_setting(&mac, "deviceId", "../../heads/planted")?;
    mac.change(PART, "came in", "went out")?;
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::UpToDate, "{:?}", mac.status());
    let refs = git(remote.0.path(), &["for-each-ref", "--format=%(refname)"])?;
    assert!(!refs.contains("heads/planted"), "{refs}");
    assert_ne!(git(remote.0.path(), &["rev-parse", "main"])?, before);
    Ok(())
}

/// The note of the images is a file in the folder: what it says is asked of git before anything goes up.
#[test]
fn e131_a_note_of_images_that_says_otherwise_sends_nothing_that_stays_out() -> Test {
    forged_images(None)?;
    forged_images(Some("--all"))
}

fn forged_images(forged: Option<&str>) -> Test {
    let (remote, mac, _phone) = pair()?;
    let big = "tidewater/big.bin";
    fs::write(mac.root.join(big), vec![b'k'; 70 * 1024])?;
    git(&mac.root, &["add", "-f", big])?;
    let who = ["-c", "user.name=Other", "-c", "user.email=other@localhost"];
    git(
        &mac.root,
        &[&who[..], &["commit", "-qm", "by hand"]].concat(),
    )?;
    let head = git(&mac.root, &["rev-parse", "HEAD"])?;
    // Itself for its own image, or for its image something that is no version.
    let image = forged.unwrap_or(head.trim());
    let map = serde_json::json!({ head.trim(): image });
    let file = mac.root.join(".git/vivarium-cloud-images.json");
    fs::write(file, serde_json::to_vec(&map)?)?;
    mac.write("tidewater/notes/after.md", "Written after.\n")?;
    mac.catch_up();
    mac.catch_up();
    let sent = git(
        remote.0.path(),
        &["log", "--all", "--name-only", "--format="],
    )?;
    assert!(sent.contains("after.md"), "{image}: {:?}", mac.status());
    assert!(!sent.contains("big.bin"), "{image}: {sent}");
    assert_eq!(mac.state(), CloudState::UpToDate, "{image}");
    Ok(())
}
