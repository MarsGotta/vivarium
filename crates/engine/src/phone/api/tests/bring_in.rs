//! Bringing a folder in from the phone, both halves in this process: the phone's copy of a folder picked in Files (invented, the
//! fixture "legacy-tidewater-space"), its inventory read on the phone without writing, a sync that carries a folder that is not a
//! work yet, and each step of the bringing in asked over the hub's real sockets and done by the Mac's engine.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant, SystemTime};

use crate::base::error::EngineError;
use crate::base::locks;
use crate::bring_in::migration::{self, FileDecision, GroupDecision, GroupKind, MigrationStage};
use crate::engine::{Engine, EngineEvent};
use crate::phone::bring_in::LeftWhy;
use crate::phone::host::bring_in::{BringInCall, BringInReply};
use crate::phone::link::{Agents, Host, Hub, HubConfig, Identity, MacTarget, PairingPayload, pair};
use crate::store::layout::MAX_FILE;
use crate::team::proposals::{
    KnownBy, MigrationGroup as Group, MigrationItem as Item, MigrationProposal as Proposal,
};

type Test = Result<(), Box<dyn Error>>;

const SPACE: &str = "vivarium: 1\nkind: author-space\n";
const FOLDER: &str = "tidewater";
const DEVICE: &str = "iPhone de prueba";

fn legacy() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/legacy-tidewater-space")
}

fn copy(from: &Path, to: &Path) -> Test {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Every file below `root`, hidden ones too, with its bytes; links are listed as links.
fn tree(root: &Path) -> Result<BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    let mut out = BTreeMap::new();
    walk(root, root, &mut out)?;
    Ok(out)
}

fn walk(base: &Path, folder: &Path, out: &mut BTreeMap<String, Vec<u8>>) -> Test {
    for entry in fs::read_dir(folder)?.flatten() {
        visit(base, &entry.path(), out)?;
    }
    Ok(())
}

fn visit(base: &Path, path: &Path, out: &mut BTreeMap<String, Vec<u8>>) -> Test {
    let name = path.strip_prefix(base)?.to_string_lossy().into_owned();
    let kind = fs::symlink_metadata(path)?.file_type();
    if kind.is_symlink() {
        out.insert(name, b"<link>".to_vec());
    } else if kind.is_dir() && !name.ends_with(".git") {
        walk(base, path, out)?;
    } else if kind.is_file() {
        out.insert(name, fs::read(path)?);
    }
    Ok(())
}

/// The visible files below `root`, as the sync and the bring-in see them.
fn visible(root: &Path) -> Result<BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    Ok(tree(root)?
        .into_iter()
        .filter(|(path, _)| !path.split('/').any(|part| part.starts_with('.')))
        .collect())
}

fn git(root: &Path, args: &[&str]) -> Test {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=Autora",
            "-c",
            "user.email=autora@example.test",
        ])
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!("git {args:?}: {}", String::from_utf8_lossy(&out.stderr)).into())
    }
}

struct Phone {
    engine: Engine,
    root: tempfile::TempDir,
    _events: mpsc::Receiver<EngineEvent>,
}

fn phone() -> Result<Phone, Box<dyn Error>> {
    let root = tempfile::tempdir()?;
    fs::write(root.path().join("vivarium.yml"), SPACE)?;
    let (events, receiver) = mpsc::channel();
    let engine = Engine::start_on_phone(events, || "2026-12-21T10:05:00Z".to_owned())?;
    engine.open_space(root.path());
    Ok(Phone {
        engine,
        root,
        _events: receiver,
    })
}

/// A folder picked in Files: the invented manuscript folder, with what a real one may also hold and the copy must pass by.
fn picked() -> Result<(tempfile::TempDir, PathBuf), Box<dyn Error>> {
    let outside = tempfile::tempdir()?;
    let folder = outside.path().join(FOLDER);
    copy(&legacy().join(FOLDER), &folder)?;
    fs::write(outside.path().join("secreto.md"), "Fuera de la carpeta.\n")?;
    std::os::unix::fs::symlink(outside.path().join("secreto.md"), folder.join("enlace.md"))?;
    std::os::unix::fs::symlink(outside.path(), folder.join("bible/fuera"))?;
    fs::write(folder.join(".DS_Store"), "litter")?;
    fs::write(folder.join("manuscript/.parte-9.md.icloud"), "placeholder")?;
    fs::File::create(folder.join("bible/grabacion.m4a"))?.set_len(MAX_FILE + 1)?;
    Ok((outside, folder))
}

#[test]
fn a_picked_folder_is_copied_whole_and_stays_as_it_was() -> Test {
    let phone = phone()?;
    let (_outside, source) = picked()?;
    let before = tree(&source)?;
    let copied = phone
        .engine
        .copy_in_folder(&source, "iCloud Drive › tidewater", &|_, _| {})?;
    assert_eq!(copied.folder, FOLDER);
    assert_eq!(copied.copied, 12);
    let left: Vec<(String, LeftWhy)> = copied
        .left
        .iter()
        .map(|left| (left.path.clone(), left.why))
        .collect();
    assert_eq!(
        left,
        [
            ("bible/grabacion.m4a".to_owned(), LeftWhy::TooBig),
            ("manuscript/parte-9.md".to_owned(), LeftWhy::NotDownloaded),
        ]
    );
    // The picked folder is only read: every byte and every name, links included, is as it was.
    assert_eq!(tree(&source)?, before);
    // The copy holds the folder's own files and nothing a link pointed at, nothing hidden and nothing too big.
    let made = visible(&phone.root.path().join(FOLDER))?;
    assert_eq!(made, visible(&legacy().join(FOLDER))?);
    assert!(!phone.root.path().join(".vivarium/phone/bring-in").exists());
    assert_eq!(
        phone.engine.brought_from()?.get(FOLDER).map(String::as_str),
        Some("iCloud Drive › tidewater")
    );
    Ok(())
}

#[test]
fn a_name_already_taken_gets_the_next_free_one() -> Test {
    let phone = phone()?;
    let (_outside, source) = picked()?;
    assert_eq!(
        phone.engine.copy_in_folder(&source, "", &|_, _| {})?.folder,
        FOLDER
    );
    let again = phone.engine.copy_in_folder(&source, "", &|_, _| {})?;
    assert_eq!(again.folder, "tidewater-2");
    assert_eq!(
        visible(&phone.root.path().join("tidewater-2"))?,
        visible(&phone.root.path().join(FOLDER))?
    );
    Ok(())
}

#[test]
fn a_folder_the_desktop_would_not_bring_in_is_not_copied() -> Test {
    let phone = phone()?;
    let outside = tempfile::tempdir()?;
    let source = outside.path().join("recetas");
    fs::create_dir_all(&source)?;
    fs::write(source.join("tortilla.md"), "Huevos y patatas.\n")?;
    let before = tree(phone.root.path())?;
    assert!(
        phone
            .engine
            .copy_in_folder(&source, "", &|_, _| {})
            .is_err()
    );
    assert_eq!(tree(phone.root.path())?, before);
    Ok(())
}

/// Half a folder would be brought in as if it were whole: one that is more than a sync takes is refused with its size and the limit,
/// before anything of it is copied.
#[test]
fn a_folder_that_is_more_than_travels_is_refused_whole_with_its_size_and_the_limit() -> Test {
    let phone = phone()?;
    let (_outside, source) = picked()?;
    let before = tree(phone.root.path())?;
    let mut weighed = 0;
    for take in 0..18_u64 {
        let recording = fs::File::create(source.join(format!("bible/toma-{take}.m4a")))?;
        recording.set_len(60 * 1024 * 1024)?;
        weighed += 60 * 1024 * 1024;
    }
    let refused = phone.engine.copy_in_folder(&source, "", &|_, _| {});
    let Err(EngineError::FolderTooBig {
        bytes, most_bytes, ..
    }) = refused
    else {
        return Err(format!("{refused:?}").into());
    };
    assert_eq!(most_bytes, 1024 * 1024 * 1024);
    assert!(bytes > weighed, "{bytes}");
    assert_eq!(tree(phone.root.path())?, before, "nothing was copied");
    Ok(())
}

#[test]
fn only_a_phone_copies_a_folder_in() -> Test {
    let root = tempfile::tempdir()?;
    fs::write(root.path().join("vivarium.yml"), SPACE)?;
    let (events, _inbox) = mpsc::channel();
    let mac = Engine::start(events, || "2026-12-21T10:00:00Z".to_owned())?;
    mac.open_space(root.path());
    let (_outside, source) = picked()?;
    assert!(mac.copy_in_folder(&source, "", &|_, _| {}).is_err());
    assert!(!root.path().join(FOLDER).exists());
    Ok(())
}

#[test]
fn the_phone_reads_the_inventory_and_writes_nothing() -> Test {
    let phone = phone()?;
    let (_outside, source) = picked()?;
    phone.engine.copy_in_folder(&source, "", &|_, _| {})?;
    let before = tree(phone.root.path())?;
    let offers = phone.engine.migration_offers();
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].folder, FOLDER);
    let view = phone.engine.migration(FOLDER)?;
    assert_eq!(
        (
            view.inventory.bible,
            view.inventory.manuscript,
            view.inventory.tone_and_skills
        ),
        (5, 3, 2)
    );
    assert_eq!(
        view.inventory.unrecognized,
        ["bible/13-chronology.docx", "notes-loose.md"]
    );
    assert_eq!(view.stage, MigrationStage::Ready);
    assert!(
        view.groups.is_empty(),
        "the phone draws no group the engine did not give"
    );
    assert_eq!(tree(phone.root.path())?, before);
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------
// Both halves over the hub
// ---------------------------------------------------------------------------------------------------------------------

struct World {
    mac: Engine,
    mac_root: tempfile::TempDir,
    phone: Phone,
    hub: Hub,
    me: Identity,
    target: MacTarget,
    _hub_folder: tempfile::TempDir,
    _mac_events: mpsc::Receiver<EngineEvent>,
}

/// The Mac's space: the legacy fixture without the folder to bring in, in git.
fn mac_space() -> Result<tempfile::TempDir, Box<dyn Error>> {
    let root = tempfile::tempdir()?;
    copy(&legacy(), root.path())?;
    fs::remove_dir_all(root.path().join(FOLDER))?;
    git(root.path(), &["init", "--quiet", "--initial-branch=main"])?;
    git(root.path(), &["add", "-A"])?;
    git(root.path(), &["commit", "--quiet", "-m", "Primera"])?;
    Ok(root)
}

async fn pair_phone(hub: &Hub) -> Result<(Identity, MacTarget), Box<dyn Error>> {
    let offer = hub.view().offer.ok_or("no window")?;
    let mut payload: PairingPayload = serde_json::from_str(&offer.payload)?;
    payload.addresses = vec!["127.0.0.1".to_owned()];
    payload.tailscale = Vec::new();
    let me = Identity::generate(DEVICE)?;
    let author = async {
        for _ in 0..200 {
            if hub.view().confirm.is_some() {
                hub.confirm_pairing();
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    };
    let (paired, ()) = tokio::join!(pair(&me, &payload, DEVICE), author);
    paired?;
    let target = MacTarget {
        fingerprint: hub.fingerprint(),
        port: hub.port().ok_or("not listening")?,
        addresses: vec!["127.0.0.1".to_owned()],
    };
    Ok((me, target))
}

async fn world() -> Result<World, Box<dyn Error>> {
    let mac_root = mac_space()?;
    let (events, receiver) = mpsc::channel();
    let mac = Engine::start(events, || "2026-12-21T10:00:00Z".to_owned())?;
    mac.open_space(mac_root.path());
    let hub_folder = tempfile::tempdir()?;
    let host: Arc<dyn Host> = Arc::new(mac.clone());
    let hub = Hub::open(HubConfig {
        folder: hub_folder.path().join("hub"),
        name: "Mac de prueba".to_owned(),
        agents: Arc::new(|| Agents {
            claude: true,
            codex: false,
        }),
        clock: Arc::new(SystemTime::now),
        on_change: Arc::new(|| {}),
        host: Some(host),
    })?;
    hub.open_pairing()?;
    let (me, target) = pair_phone(&hub).await?;
    Ok(World {
        mac,
        mac_root,
        phone: phone()?,
        hub,
        me,
        target,
        _hub_folder: hub_folder,
        _mac_events: receiver,
    })
}

impl World {
    async fn sync(&self) -> Test {
        self.phone
            .engine
            .sync_with_mac(&self.me, &self.target, DEVICE, &|_| {})
            .await?;
        Ok(())
    }

    async fn ask(&self, call: BringInCall) -> Result<BringInReply, Box<dyn Error>> {
        Ok(self
            .phone
            .engine
            .ask_mac_bring_in(&self.me, &self.target, DEVICE, call, false)
            .await?)
    }

    async fn stage(&self) -> Result<MigrationStage, Box<dyn Error>> {
        match self
            .ask(BringInCall::View {
                folder: FOLDER.to_owned(),
            })
            .await?
        {
            BringInReply::View { migration, .. } => {
                Ok(serde_json::from_value(migration["stage"].clone())?)
            }
            other => Err(format!("not a view: {other:?}").into()),
        }
    }

    async fn wait_for(&self, stage: MigrationStage) -> Test {
        let deadline = Instant::now() + Duration::from_secs(30);
        while self.stage().await? != stage {
            assert!(
                Instant::now() < deadline,
                "the bring-in never reached {stage:?}"
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        // The thread that converted ends a moment after the stage says so.
        tokio::time::sleep(Duration::from_millis(300)).await;
        Ok(())
    }

    /// The proposal the assistant makes of the fixture's bible, kept on the Mac as its run would keep it.
    fn propose_on_the_mac(&self) -> Test {
        let item = |name: &str, quote: &str| Item {
            name: name.to_owned(),
            between: None,
            label: None,
            known_by: None,
            quote: quote.to_owned(),
            draft_from: None,
        };
        let relationships = Proposal {
            group: Group::Relationships,
            source: "bible/09-relationships.md".to_owned(),
            items: vec![Item {
                between: Some(vec!["Nora Vance".to_owned(), "Iris Calloway".to_owned()]),
                ..item(
                    "Nora e Iris",
                    "Comparten un barco desde los quince y nunca han hablado de quién lo paga.",
                )
            }],
        };
        let secrets = Proposal {
            group: Group::Secrets,
            source: "bible/11-secrets.md".to_owned(),
            items: vec![Item {
                known_by: Some(vec![KnownBy {
                    who: "Nora Vance".to_owned(),
                    since: Some("always".to_owned()),
                }]),
                ..item(
                    "Las cartas",
                    "Nora guarda las cartas que Iris nunca recibió.",
                )
            }],
        };
        let mut state = locks::lock(&self.mac.state);
        let space = self.mac_root.path().canonicalize()?;
        migration::start_proposal(&mut state.store, &space, FOLDER, &self.mac.kit)?;
        migration::propose(
            &mut state.store,
            &space,
            FOLDER,
            &self.mac.kit,
            relationships,
        )?;
        migration::propose(&mut state.store, &space, FOLDER, &self.mac.kit, secrets)?;
        migration::finish_proposal(&mut state.store, &space, FOLDER)?;
        Ok(())
    }

    async fn decide_everything(&self) -> Test {
        let file = BringInCall::File {
            folder: FOLDER.to_owned(),
            path: "bible/13-chronology.docx".to_owned(),
            decision: Some(FileDecision::Archive),
        };
        assert!(matches!(self.ask(file).await?, BringInReply::View { .. }));
        for kind in [
            GroupKind::Characters,
            GroupKind::Relationships,
            GroupKind::Secrets,
            GroupKind::Branches,
        ] {
            let group = BringInCall::Group {
                folder: FOLDER.to_owned(),
                kind,
                decision: GroupDecision::Accepted,
            };
            match self.ask(group).await? {
                BringInReply::View { migration, .. } => {
                    let decided = migration["groups"]
                        .as_array()
                        .ok_or("no groups")?
                        .iter()
                        .any(|group| {
                            group["kind"] == serde_json::to_value(kind).unwrap_or_default()
                                && group["decision"] == "accepted"
                        });
                    assert!(decided, "{kind:?} is accepted on the Mac");
                }
                other => return Err(format!("not a view: {other:?}").into()),
            }
        }
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_sync_carries_a_folder_that_is_not_a_work_yet() -> Test {
    let world = world().await?;
    world.sync().await?;
    let (_outside, source) = picked()?;
    world.phone.engine.copy_in_folder(&source, "", &|_, _| {})?;
    // The phone's half: the copy waits as changes of the phone's own, and nothing of it is a work.
    let waiting = world.phone.engine.sync_state()?;
    assert_eq!(waiting.files, 12);
    world.sync().await?;
    // The Mac's half: the folder is in its space byte for byte, offered to bring in, and in its history.
    assert_eq!(
        visible(&world.mac_root.path().join(FOLDER))?,
        visible(&legacy().join(FOLDER))?
    );
    let offers = world.mac.migration_offers();
    assert_eq!(
        offers
            .iter()
            .map(|offer| offer.folder.as_str())
            .collect::<Vec<_>>(),
        [FOLDER]
    );
    assert_eq!(world.phone.engine.sync_state()?.files, 0);
    drop(world.hub);
    Ok(())
}

impl World {
    /// The folder copied on the phone, carried to the Mac, proposed, decided and applied there.
    async fn bring_in_on_the_mac(&self) -> Test {
        self.sync().await?;
        let (_outside, source) = picked()?;
        self.phone.engine.copy_in_folder(&source, "", &|_, _| {})?;
        self.sync().await?;
        assert_eq!(self.stage().await?, MigrationStage::Ready);
        self.propose_on_the_mac()?;
        assert_eq!(self.stage().await?, MigrationStage::Proposal);
        self.decide_everything().await?;
        let apply = BringInCall::Apply {
            folder: FOLDER.to_owned(),
        };
        assert_eq!(
            self.ask(apply).await?,
            BringInReply::Applied { problem: None }
        );
        self.wait_for(MigrationStage::Done).await
    }

    /// The Mac's result, as the next sync brings it to the phone.
    async fn assert_the_result_came_back(&self) -> Test {
        self.sync().await?;
        let phone = visible(self.phone.root.path())?;
        assert_eq!(phone, visible(self.mac_root.path())?);
        assert!(phone.contains_key("tidewater/index.md"));
        assert!(phone.contains_key("tidewater/archive/bible/04-nora-vance.md"));
        assert!(!phone.contains_key("tidewater/bible/04-nora-vance.md"));
        let legacy = tree(&legacy())?;
        assert_eq!(
            phone.get("redes/calendario.md"),
            legacy.get("redes/calendario.md")
        );
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_mac_does_each_step_and_its_result_comes_back_by_a_sync() -> Test {
    let world = world().await?;
    world.bring_in_on_the_mac().await?;
    // The Mac converted; the phone converted nothing until the sync brought the result.
    let original = world
        .phone
        .root
        .path()
        .join("tidewater/bible/04-nora-vance.md");
    assert!(original.exists());
    world.assert_the_result_came_back().await?;
    // Going back is the Mac's too, and reaches the phone the same way.
    let undo = BringInCall::Undo {
        folder: FOLDER.to_owned(),
    };
    assert!(matches!(
        world.ask(undo).await?,
        BringInReply::Undone { .. }
    ));
    world.sync().await?;
    let back = visible(&world.phone.root.path().join(FOLDER))?;
    assert_eq!(back, visible(&legacy().join(FOLDER))?);
    drop(world.hub);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_step_the_mac_cannot_do_is_refused_with_a_word() -> Test {
    let world = world().await?;
    let missing = world
        .ask(BringInCall::View {
            folder: "../fuera".to_owned(),
        })
        .await?;
    assert!(
        matches!(missing, BringInReply::Refused { ref reason, .. } if reason == "notFound"),
        "{missing:?}"
    );
    let undecided = world.ask(BringInCall::Group {
        folder: "redes".to_owned(),
        kind: GroupKind::Characters,
        decision: GroupDecision::Accepted,
    });
    assert!(matches!(undecided.await?, BringInReply::Refused { .. }));
    drop(world.hub);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_folder_copied_before_the_first_sync_travels_with_it() -> Test {
    let world = world().await?;
    let (_outside, source) = picked()?;
    world.phone.engine.copy_in_folder(&source, "", &|_, _| {})?;
    world.sync().await?;
    let carried = visible(&world.mac_root.path().join(FOLDER))?;
    assert_eq!(carried, visible(&legacy().join(FOLDER))?);
    assert_eq!(world.phone.engine.sync_state()?.files, 0);
    drop(world.hub);
    Ok(())
}

#[test]
fn of_two_names_that_differ_only_in_case_the_second_stays_and_is_said() -> Test {
    let phone = phone()?;
    let (_outside, source) = picked()?;
    let apart = with_names_in_two_cases(&source)?;
    let copied = phone.engine.copy_in_folder(&source, "", &|_, _| {})?;
    let same = copied
        .left
        .iter()
        .filter(|left| left.why == LeftWhy::SameName);
    let same: Vec<&str> = same.map(|left| left.path.as_str()).collect();
    // A disk that keeps only one of each has nothing to leave.
    let expected: &[&str] = if apart {
        &["bible/nota.md", "notas"]
    } else {
        &[]
    };
    assert_eq!(same, expected);
    let folder = phone.root.path().join(FOLDER);
    assert_eq!(
        fs::read(folder.join("bible/Nota.md"))?,
        fs::read(source.join("bible/Nota.md"))?
    );
    assert_eq!(folder.join("Notas/b.md").exists(), !apart);
    Ok(())
}

/// A note and a folder of notes, each written in two cases. Says whether the disk keeps them apart.
fn with_names_in_two_cases(source: &Path) -> Result<bool, Box<dyn Error>> {
    fs::write(source.join("bible/Nota.md"), "Una nota.\n")?;
    fs::write(source.join("bible/nota.md"), "Otra nota.\n")?;
    for (folder, file) in [("Notas", "a.md"), ("notas", "b.md")] {
        fs::create_dir_all(source.join(folder))?;
        fs::write(source.join(folder).join(file), "Algo.\n")?;
    }
    Ok(fs::read(source.join("bible/Nota.md"))? == b"Una nota.\n")
}

#[test]
fn a_folder_with_the_name_of_another_but_for_its_case_gets_the_next_free_one() -> Test {
    let phone = phone()?;
    fs::create_dir(phone.root.path().join("Tidewater"))?;
    let (_outside, source) = picked()?;
    let copied = phone.engine.copy_in_folder(&source, "", &|_, _| {})?;
    assert_eq!(copied.folder, "tidewater-2");
    Ok(())
}
