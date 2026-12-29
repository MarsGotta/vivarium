//! «Parar»: the download of a space ends between one piece and the next, stays ready to go on, and says which trees are here.

use super::super::cloud::arriving::{LOOKS_LEFT, SAID};
use super::*;
use crate::{CloudArriving, CloudProgress};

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
            crate::store::cloud::set_stopped(&engine.root()?, false);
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
fn e128_a_stopped_download_that_goes_on_no_longer_says_so() -> Test {
    let (_remote, _mac, engine, _folder) = left_unfinished(true)?;
    engine.resume_bringing();
    let cut = engine.cloud_status().cut.ok_or("not cut")?;
    assert!(!cut.stopped, "{cut:?}");
    engine.cloud_catch_up();
    assert!(engine.cloud_status().cut.is_none());
    Ok(())
}
