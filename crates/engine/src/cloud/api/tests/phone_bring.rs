//! The phone's own way to a space: from the empty one the app opens on, into the same folder.

use super::*;
use crate::cloud::payload::{CloudConnect, CloudOutcome, CloudRefusal, CloudState};
use crate::engine::{Engine, EngineEvent};

/// A phone as the app first opens it: a space with its mark, in a folder beside the device's own.
struct Fresh {
    documents: tempfile::TempDir,
}

impl Fresh {
    fn new() -> Made<Self> {
        let documents = tempfile::tempdir()?;
        write(documents.path(), "space/vivarium.yml", EMPTY_SPACE)?;
        fs::create_dir_all(documents.path().join("device"))?;
        Ok(Self { documents })
    }

    fn root(&self) -> Made<PathBuf> {
        Ok(fs::canonicalize(self.documents.path())?.join("space"))
    }

    /// The app opening on it.
    fn open(&self) -> Made<(Engine, mpsc::Receiver<EngineEvent>)> {
        let (engine, events) = engine("iPad")?;
        engine.keep_cloud_notes_in(&self.documents.path().join("device"));
        engine.open_space(&self.root()?);
        Ok((engine, events))
    }

    fn asked(&self, remote: &Remote) -> Made<CloudConnect> {
        let mut asked = request(&remote.address(), "iPad");
        asked.folder = Some(self.root()?.to_string_lossy().into_owned());
        Ok(asked)
    }
}

fn a_mac_with_a_copy() -> Made<(Remote, Device)> {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    Ok((remote, mac))
}

/// The bringing ended, and the phone holds what the Mac does, its mark included.
fn all_came(told: &CloudOutcome, root: &Path, mac: &Device) -> Test {
    assert!(matches!(told, CloudOutcome::Done { .. }), "{told:?}");
    for path in ["vivarium.yml", PART, NORA] {
        assert_eq!(
            fs::read_to_string(root.join(path))?,
            mac.read(path)?,
            "{path}"
        );
    }
    Ok(())
}

#[test]
fn e128_the_empty_space_of_a_phone_takes_the_one_of_the_copy_and_stays_connected() -> Test {
    PHONES.set(Phones::Named);
    let (remote, mac) = a_mac_with_a_copy()?;
    let phone = Fresh::new()?;
    let (engine, _events) = phone.open()?;
    let told = engine.bring_cloud_space(&phone.asked(&remote)?);
    let root = phone.root()?;
    all_came(&told, &root, &mac)?;
    assert_eq!(
        fs::read_to_string(root.join(".vivarium/phone/before-copy/vivarium.yml"))?,
        EMPTY_SPACE
    );
    git(&root, &["fsck", "--connectivity-only"])?;
    // The app opened again, on whatever path iOS gives it.
    let (again, _events) = phone.open()?;
    // Still connected, and not «Al día» until the copy has answered in this session.
    let before = again.cloud_status().state;
    assert!(
        matches!(before, CloudState::CatchingUp { .. }),
        "{before:?}"
    );
    again.cloud_catch_up();
    assert_eq!(again.cloud_status().state, CloudState::UpToDate);
    assert!(again.cloud_status().questions.is_empty());
    Ok(())
}

#[test]
fn e128_a_phone_cut_before_the_first_file_opens_and_goes_on() -> Test {
    PHONES.set(Phones::Named);
    let (remote, mac) = a_mac_with_a_copy()?;
    let phone = Fresh::new()?;
    let root = phone.root()?;
    drop(phone.open()?);
    cut_after_the_list(&root, &remote)?;
    let (engine, _events) = phone.open()?;
    let told = engine.bring_cloud_space(&phone.asked(&remote)?);
    all_came(&told, &root, &mac)
}

#[test]
fn e128_a_phone_that_holds_something_of_hers_is_not_filled_over() -> Test {
    PHONES.set(Phones::Named);
    let (remote, _mac) = a_mac_with_a_copy()?;
    let phone = Fresh::new()?;
    write(&phone.root()?, "Mareas/index.md", "Nora\n")?;
    let (engine, _events) = phone.open()?;
    let told = engine.bring_cloud_space(&phone.asked(&remote)?);
    let taken = CloudOutcome::Refused {
        why: CloudRefusal::FolderTaken,
    };
    assert_eq!(format!("{told:?}"), format!("{taken:?}"));
    Ok(())
}
