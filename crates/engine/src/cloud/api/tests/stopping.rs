//! «Parar»: the download of a space ends between one piece and the next, stays ready to go on, and says which trees are here.

use super::*;
use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::cloud::api::arriving::{LOOKS_LEFT, SAID};
use crate::cloud::api::land::DURING;
use crate::cloud::payload::{
    CloudArriving, CloudConnect, CloudOutcome, CloudProgress, CloudRefusal, CloudState, CloudStatus,
};
use crate::engine::{Engine, EngineEvent};
use crate::library::event::LibraryEvent;
use crate::library::payload::SpaceStatus;
use crate::text::payload::Block;

/// The Mac's space in the copy, and an empty folder for another device.
fn to_bring() -> Made<(Remote, Device, Engine, CloudConnect, tempfile::TempDir)> {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let folder = tempfile::tempdir()?;
    let root = fs::canonicalize(folder.path())?.join("Space");
    let (engine, _events) = engine("iPad")?;
    let mut asked = request(&remote.address(), "iPad");
    asked.folder = Some(root.to_string_lossy().into_owned());
    Ok((remote, mac, engine, asked, folder))
}

/// Brings the space pressing «Parar» after `looks` looks; whether it was stopped.
fn stopped_after(looks: usize) -> Made<bool> {
    let (_remote, mac, engine, asked, _folder) = to_bring()?;
    LOOKS_LEFT.set(Some(looks));
    let told = engine.bring_cloud_space(&asked);
    if LOOKS_LEFT.replace(None).is_some() {
        assert!(
            matches!(told, CloudOutcome::Done { .. }),
            "{looks} {told:?}"
        );
        return Ok(false);
    }
    let cut = matches!(
        &told,
        CloudOutcome::Refused {
            why: CloudRefusal::Cut { .. }
        }
    );
    assert!(cut, "{looks} {told:?}");
    let root = PathBuf::from(asked.folder.as_deref().ok_or("no folder")?);
    assert_waits(&engine, &root);
    assert_goes_on(&engine, &asked, &mac, looks)?;
    Ok(true)
}

/// Stopped, it does not go on by itself and is not taken for a whole space.
fn assert_waits(engine: &Engine, root: &Path) {
    let before = files_under(root);
    engine.cloud_tick();
    engine.cloud_catch_up();
    assert_eq!(files_under(root), before);
    // Once the library can open, the space says that she stopped it.
    if engine.root().is_ok() {
        assert!(engine.cloud_status().cut.is_some_and(|cut| cut.stopped));
    }
}

fn assert_goes_on(engine: &Engine, asked: &CloudConnect, mac: &Device, looks: usize) -> Test {
    let told = engine.bring_cloud_space(asked);
    assert!(
        matches!(told, CloudOutcome::Done { .. }),
        "{looks} {told:?}"
    );
    let root = PathBuf::from(asked.folder.as_deref().ok_or("no folder")?);
    for path in [PART, NORA, "voice/index.md", "vivarium.yml"] {
        assert_eq!(
            fs::read_to_string(root.join(path))?,
            mac.read(path)?,
            "{looks} {path}"
        );
    }
    assert!(engine.cloud_status().cut.is_none());
    assert!(engine.cloud_status().questions.is_empty(), "{looks}");
    Ok(())
}

fn files_under(root: &Path) -> usize {
    let Ok(entries) = fs::read_dir(root) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name() != ".git")
        .map(|entry| files_under(&entry.path()) + 1)
        .sum()
}

#[test]
fn e128_parar_at_any_piece_leaves_it_ready_to_go_on() -> Test {
    let mut stops = 0;
    for looks in (0..).step_by(3) {
        if !stopped_after(looks)? {
            break;
        }
        stops += 1;
    }
    assert!(stops > 4, "only {stops} stops");
    Ok(())
}

#[test]
fn e128_her_own_retry_goes_on_with_a_stopped_download() -> Test {
    let (_remote, _mac, engine, asked, _folder) = to_bring()?;
    LOOKS_LEFT.set(Some(12));
    let told = engine.bring_cloud_space(&asked);
    LOOKS_LEFT.set(None);
    assert!(matches!(told, CloudOutcome::Refused { .. }), "{told:?}");
    engine.open_space(Path::new(asked.folder.as_deref().ok_or("no folder")?));
    engine.cloud_catch_up();
    assert!(engine.cloud_status().cut.is_some());
    engine.resume_bringing();
    engine.cloud_catch_up();
    assert!(
        engine.cloud_status().cut.is_none(),
        "{:?}",
        engine.cloud_status()
    );
    Ok(())
}

/// A device that began to bring the space at `address` and was cut after `looks` looks, with what its screens are told, what it asked
/// for and the folder it goes to.
type Cut = (
    Engine,
    mpsc::Receiver<EngineEvent>,
    CloudConnect,
    tempfile::TempDir,
);

fn cut_after(looks: usize, address: &str) -> Made<Cut> {
    let folder = tempfile::tempdir()?;
    let root = fs::canonicalize(folder.path())?.join("Space");
    let (engine, events) = engine("iPad")?;
    let mut asked = request(address, "iPad");
    asked.folder = Some(root.to_string_lossy().into_owned());
    LOOKS_LEFT.set(Some(looks));
    let _ = engine.bring_cloud_space(&asked);
    LOOKS_LEFT.set(None);
    Ok((engine, events, asked, folder))
}

/// Whether the screens were told that another space is open, since it was last asked.
fn told_of_a_space(events: &mpsc::Receiver<EngineEvent>) -> bool {
    let mut told = events.try_iter();
    told.any(|event| matches!(event, EngineEvent::Library(LibraryEvent::Space)))
}

/// «Ya puedes entrar. El resto sigue llegando.»: the screens are told the moment the space opens, with the rest of it still to come.
#[test]
fn e128_the_screens_are_told_that_she_can_go_in_before_the_rest_arrives() -> Test {
    let (remote, ..) = to_bring()?;
    for looks in 1..200 {
        let (engine, events, _, _folder) = cut_after(looks, &remote.address())?;
        let opened = engine.root().is_ok();
        assert_eq!(told_of_a_space(&events), opened, "{looks}");
        if opened {
            assert!(engine.cloud_status().cut.is_some(), "{looks}");
            return Ok(());
        }
    }
    Err("never cut with the space open".into())
}

/// She is in the space and writing in a tree that arrived whole when the download, cut before, goes on: what she has open stays open.
#[test]
fn e128_a_download_that_goes_on_leaves_what_she_has_open() -> Test {
    let (remote, ..) = to_bring()?;
    let part = "branches/part-1.md";
    for looks in 1..200 {
        let (engine, events, asked, _folder) = cut_after(looks, &remote.address())?;
        let Ok(open) = engine.open_branch("tidewater", part) else {
            continue;
        };
        told_of_a_space(&events);
        let told = engine.bring_cloud_space(&asked);
        assert!(matches!(told, CloudOutcome::Done { .. }), "{told:?}");
        assert!(!told_of_a_space(&events), "she was in it already");
        let hers: Vec<_> = open.blocks.into_iter().map(Block::unchanged_edit).collect();
        let saved = engine.save_branch("tidewater", part, hers, &open.revision, false, None);
        assert!(saved.is_ok(), "{saved:?}");
        return Ok(());
    }
    Err("never cut with a tree to open".into())
}

/// Half a tree is not in the library nor offered as a folder to add, though she is in the space; whole, it is in the library.
#[test]
fn e128_a_tree_is_in_the_library_once_it_has_come_whole() -> Test {
    let (remote, ..) = to_bring()?;
    for looks in 1..200 {
        let (engine, _events, asked, _folder) = cut_after(looks, &remote.address())?;
        let half = engine.root().is_ok_and(|root| {
            root.join("tidewater").is_dir() && !root.join("tidewater/index.md").exists()
        });
        if !half {
            continue;
        }
        assert_eq!(in_the_library(&engine), [""; 0]);
        assert_eq!(engine.folder_offers()?, []);
        let told = engine.bring_cloud_space(&asked);
        assert!(matches!(told, CloudOutcome::Done { .. }), "{told:?}");
        assert_eq!(in_the_library(&engine), ["tidewater"]);
        return Ok(());
    }
    Err("never cut with half a tree".into())
}

fn in_the_library(engine: &Engine) -> Vec<String> {
    match engine.space_status() {
        SpaceStatus::Space { works, .. } => works.into_iter().map(|work| work.id).collect(),
        _ => Vec::new(),
    }
}

/// A history like the one of a work written for years: more versions than go up at a time.
fn written_for_years(device: &Device) -> Test {
    let first = device.engine.record_for_the_copy(&device.root);
    first.ok_or("not recorded")?;
    let author = ["-c", "user.name=Nora", "-c", "user.email=nora@example.test"];
    for _ in 0..60 {
        let day = ["commit", "--quiet", "--allow-empty", "-m", "One more day"];
        git(&device.root, &[&author[..], &day[..]].concat())?;
    }
    Ok(())
}

/// What «Desconectar» answered, once she has pressed it.
type Pressed = Arc<Mutex<Option<std::thread::JoinHandle<Result<CloudStatus, EngineError>>>>>;

/// The first part of the next upload goes, and she presses «Desconectar» before the second, which waits until that is known.
fn presses_before_the_second_part(device: &Device) -> Pressed {
    let pressed = Pressed::default();
    let (engine, kept) = (device.engine.clone(), Arc::clone(&pressed));
    let presses = move || {
        let hers = engine.clone();
        *lock(&kept) = Some(std::thread::spawn(move || hers.disconnect_cloud()));
        while !engine.is_leaving() {
            std::thread::yield_now();
        }
    };
    let once_the_first_went = move || DURING.set(Some(("step", Box::new(presses))));
    DURING.set(Some(("step", Box::new(once_the_first_went))));
    pressed
}

fn has_disconnected(pressed: &Pressed) -> Test {
    assert!(DURING.take().is_none(), "it went in one");
    let pressed = lock(pressed).take().ok_or("not pressed")?;
    pressed.join().map_err(|_| "it did not disconnect")??;
    Ok(())
}

/// E131. She presses «Desconectar» while a long first upload is under way: it ends between one part of it and the next, what is up
/// stays up, and nothing else of hers goes until she connects again.
#[test]
fn e131_disconnecting_during_an_upload_ends_it_there() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    written_for_years(&mac)?;
    let pressed = presses_before_the_second_part(&mac);
    mac.connect(&remote)?;
    has_disconnected(&pressed)?;
    assert_eq!(mac.state(), CloudState::NotConnected);
    let up = git(remote.0.path(), &["rev-list", "--count", "main"])?;
    assert_eq!(up.trim(), "50");
    mac.connect(&remote)?;
    assert_eq!(mac.state(), CloudState::UpToDate);
    assert_eq!(remote.head()?, git(&mac.root, &["rev-parse", "HEAD"])?);
    Ok(())
}

#[test]
fn e128_the_trees_arrive_under_their_own_titles() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.write("mareas/index.md", &tree_index("title: Las mareas\n"))?;
    mac.write("untold/index.md", &tree_index(""))?;
    mac.write("loose/index.md", "Not a tree.\n")?;
    mac.connect(&remote)?;
    SAID.take();
    let _phone = Device::brought("iPad", &remote)?;
    let said = SAID.take();
    let last = said.last().ok_or("nothing said")?;
    let named: Vec<&str> = last.trees.iter().map(|tree| tree.name.as_str()).collect();
    assert_eq!(named, ["Las mareas", "Tidewater", ""]);
    assert_each_waits_comes_and_stays(&said);
    Ok(())
}

fn tree_index(more: &str) -> String {
    format!("---\nokf_version: \"0.1\"\n{more}---\n")
}

/// The voice and each tree only ever go from waiting to coming to here.
fn assert_each_waits_comes_and_stays(said: &[CloudProgress]) {
    let order = |state: CloudArriving| match state {
        CloudArriving::Waiting => 0,
        CloudArriving::Coming => 1,
        CloudArriving::Here => 2,
    };
    let listed: Vec<Vec<u8>> = said
        .iter()
        .filter(|progress| !progress.trees.is_empty())
        .map(|progress| {
            let voice = progress.voice.into_iter();
            let trees = progress.trees.iter().map(|tree| tree.state);
            voice.chain(trees).map(order).collect()
        })
        .collect();
    let forward = |pair: &[Vec<u8>]| pair[0].iter().zip(&pair[1]).all(|(was, is)| was <= is);
    assert!(listed.windows(2).all(forward), "{listed:?}");
    assert!(listed.first().is_some_and(|first| first.contains(&0)));
    assert!(
        listed
            .last()
            .is_some_and(|last| last.iter().all(|state| *state == 2))
    );
}

#[test]
fn e129_getting_in_again_during_a_cut_download_goes_on_with_it() -> Test {
    for looks in 1..200 {
        let (remote, _mac, engine, asked, _folder) = to_bring()?;
        LOOKS_LEFT.set(Some(looks));
        let _ = engine.bring_cloud_space(&asked);
        LOOKS_LEFT.set(None);
        // The library opens before the download ends.
        if engine.root().is_err() || engine.cloud_status().cut.is_none() {
            continue;
        }
        assert_eq!(engine.cloud_status().address, Some(remote.address()));
        let told = engine.connect_cloud(&typed(&remote.address()))?;
        assert!(matches!(told, CloudOutcome::Done { .. }), "{told:?}");
        assert!(engine.cloud_status().cut.is_none());
        return Ok(());
    }
    Err("never cut with the library open".into())
}

/// What she types to get in again.
fn typed(address: &str) -> CloudConnect {
    let mut typed = request(address, "iPad");
    typed.key = Some("new key".to_owned());
    typed
}

/// R1. The note of this installation is what says a half-filled folder is its own: without it nothing is sent.
#[test]
fn e131_a_cut_download_whose_note_is_lost_asks_and_sends_nothing() -> Test {
    for looks in 1..200 {
        let (remote, _mac, first, asked, _folder) = to_bring()?;
        LOOKS_LEFT.set(Some(looks));
        let _ = first.bring_cloud_space(&asked);
        LOOKS_LEFT.set(None);
        if first.root().is_err() || first.cloud_status().cut.is_none() {
            continue;
        }
        let root = first.root()?;
        // Another installation, or this one without its notes.
        let (engine, _events) = engine("iPad")?;
        engine.open_space(&root);
        let before = files_under(&root);
        engine.cloud_tick();
        engine.cloud_catch_up();
        let told = engine.connect_cloud(&typed(&remote.address()))?;
        let refused = matches!(
            told,
            CloudOutcome::Refused {
                why: CloudRefusal::FolderTaken
            }
        );
        assert!(refused, "{told:?}");
        let status = engine.cloud_status();
        assert_eq!((status.address, status.cut), (None, None));
        assert_eq!(files_under(&root), before);
        return Ok(());
    }
    Err("never cut with the library open".into())
}

/// A download with the library open that did not end: by «Parar» when `pressed`, by the network otherwise.
fn left_unfinished(pressed: bool) -> Made<(Remote, Device, Engine, tempfile::TempDir)> {
    for looks in 1..200 {
        let (remote, mac, engine, asked, folder) = to_bring()?;
        LOOKS_LEFT.set(Some(looks));
        let _ = engine.bring_cloud_space(&asked);
        LOOKS_LEFT.set(None);
        if engine.root().is_err() || engine.cloud_status().cut.is_none() {
            continue;
        }
        if !pressed {
            // What a cut of the network leaves: nobody noted a stop.
            cloud::set_stopped(&engine.root()?, false);
        }
        return Ok((remote, mac, engine, folder));
    }
    Err("never cut with the library open".into())
}

#[test]
fn e128_a_stopped_download_says_she_stopped_it_and_a_cut_one_does_not() -> Test {
    for pressed in [true, false] {
        let (_remote, _mac, engine, _folder) = left_unfinished(pressed)?;
        let cut = engine.cloud_status().cut.ok_or("not cut")?;
        assert_eq!(cut.stopped, pressed, "{cut:?}");
    }
    Ok(())
}

#[test]
fn e128_poner_al_dia_lets_a_stopped_download_go_on() -> Test {
    let (_remote, _mac, engine, _folder) = left_unfinished(true)?;
    engine.catch_up_cloud();
    let cut = engine.cloud_status().cut.ok_or("not cut")?;
    assert!(!cut.stopped, "{cut:?}");
    Ok(())
}

#[test]
fn e128_a_stopped_download_that_goes_on_no_longer_says_so() -> Test {
    let (_remote, _mac, engine, _folder) = left_unfinished(true)?;
    engine.resume_bringing();
    let cut = engine.cloud_status().cut.ok_or("not cut")?;
    assert!(!cut.stopped, "{cut:?}");
    engine.cloud_catch_up();
    assert!(engine.cloud_status().cut.is_none());
    Ok(())
}
