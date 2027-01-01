//! A phone and its Mac keep one author space, tried with real sockets and both sides in this process: the Mac is the engine behind
//! the hub's listener, the phone is another engine and the channel's client.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, SystemTime};

use serde_json::value::{RawValue, to_raw_value};

use crate::base::base64;
use crate::engine::{Engine, EngineEvent};
use crate::phone::host::ai::{AiCall, AiContext, AiReply};
use crate::phone::host::bring_in::{BringInCall, BringInReply};
use crate::phone::host::{ai as team, bring_in as bringing};
use crate::phone::link::{
    Agents, Caller, Host, Hub, HubConfig, Identity, MacTarget, PairingPayload, pair,
};
use crate::phone::rounds as syncing;
use crate::phone::rounds::told::{SyncChoice, SyncError, SyncReport};
use crate::phone::rounds::{Begin, Call, FileState, Merged, Reply, SyncContext};
use crate::store::{self, Moment};
use crate::text::payload::Block;
use crate::tree::draft::{RootDecision, TreeDraft};

pub(crate) type Test = Result<(), Box<dyn Error>>;

const PART: &str = "branches/part-1.md";
const TEXT: &str = "---\ntype: Branch\nx-vivarium-level: part\ntitle: Parte (I)\n---\n\nPrimera frase, con tilde: así.\n\nSegunda frase, la del medio.\n\nTercera frase, la del final.\n";

fn media() -> Vec<u8> {
    // Bigger than one piece of a file, and no text.
    (0..500_000_u32)
        .map(|n| u8::try_from(n.wrapping_mul(2_654_435_761) >> 24).unwrap_or(0))
        .collect()
}

fn write_all(root: &Path, files: &[(&str, Vec<u8>)]) -> Test {
    for (relative, bytes) in files {
        let file = root.join(relative);
        fs::create_dir_all(file.parent().ok_or("no folder")?)?;
        fs::write(file, bytes)?;
    }
    Ok(())
}

pub(crate) fn git(root: &Path, args: &[&str]) -> Result<String, Box<dyn Error>> {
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
    if !out.status.success() {
        return Err(format!("git {args:?}: {}", String::from_utf8_lossy(&out.stderr)).into());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

pub(crate) struct Side {
    pub(crate) engine: Engine,
    pub(crate) root: tempfile::TempDir,
    _events: mpsc::Receiver<EngineEvent>,
}

impl Side {
    pub(crate) fn path(&self, relative: &str) -> PathBuf {
        self.root.path().join(relative)
    }

    pub(crate) fn read(&self, relative: &str) -> Result<Vec<u8>, Box<dyn Error>> {
        Ok(fs::read(self.path(relative))?)
    }

    pub(crate) fn text(&self, relative: &str) -> Result<String, Box<dyn Error>> {
        Ok(String::from_utf8(self.read(relative)?)?)
    }
}

const SPACE: &str = "vivarium: 1\nkind: author-space\n";
const INDEX: &str = "---\nokf_version: \"0.3\"\ntitle: Mareas\n---\n";

/// A Mac with a work, a picture, git and the things that are the Mac's alone.
fn mac_side() -> Result<Side, Box<dyn Error>> {
    let root = tempfile::tempdir()?;
    write_all(
        root.path(),
        &[
            ("vivarium.yml", SPACE.as_bytes().to_vec()),
            ("work/index.md", INDEX.as_bytes().to_vec()),
            ("work/branches/part-1.md", TEXT.as_bytes().to_vec()),
            ("work/media/cover.bin", media()),
            (".vivarium/index.sqlite", b"a cache".to_vec()),
            (".vivarium/agent/identity.md", b"the Mac's own".to_vec()),
        ],
    )?;
    git(root.path(), &["init", "--quiet", "--initial-branch=main"])?;
    git(root.path(), &["add", "work", "vivarium.yml"])?;
    git(root.path(), &["commit", "--quiet", "-m", "Primera"])?;
    let (events, receiver) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-21T10:00:00Z".to_owned())?;
    engine.open_space(root.path());
    Ok(Side {
        engine,
        root,
        _events: receiver,
    })
}

/// A phone with a space and no works.
fn phone_side() -> Result<Side, Box<dyn Error>> {
    // A folder on a volume that tells case apart, as an iPhone's does, when one is given.
    let root = std::env::var_os("VIVARIUM_TEST_PHONE_DIR")
        .map_or_else(tempfile::tempdir, tempfile::tempdir_in)?;
    write_all(root.path(), &[("vivarium.yml", SPACE.as_bytes().to_vec())])?;
    let (events, receiver) = mpsc::channel();
    let engine = Engine::start_on_phone(events, || "2026-12-21T10:05:00Z".to_owned())?;
    engine.open_space(root.path());
    Ok(Side {
        engine,
        root,
        _events: receiver,
    })
}

pub(crate) struct World {
    pub(crate) mac: Side,
    pub(crate) phone: Side,
    pub(crate) hub: Hub,
    pub(crate) me: Identity,
    pub(crate) target: MacTarget,
    _folder: tempfile::TempDir,
}

/// A Mac a test stands between the phone and its engine, which hears each step as its messages.
pub(crate) trait Double: Send + Sync {
    fn serve(&self, context: &SyncContext<'_>, call: Call) -> Reply;

    fn space(&self) -> Option<String> {
        None
    }

    fn serve_ai(&self, _: &AiContext<'_>, _: AiCall) -> AiReply {
        AiReply::refused("noSpace")
    }

    fn serve_bring_in(&self, _: &AiContext<'_>, _: BringInCall) -> BringInReply {
        BringInReply::refused("noSpace")
    }
}

impl Double for Engine {
    fn serve(&self, context: &SyncContext<'_>, call: Call) -> Reply {
        self.serve_sync(context, call)
    }

    fn space(&self) -> Option<String> {
        self.space_id()
    }

    fn serve_ai(&self, context: &AiContext<'_>, call: AiCall) -> AiReply {
        self.serve_phone_ai(context, call)
    }

    fn serve_bring_in(&self, context: &AiContext<'_>, call: BringInCall) -> BringInReply {
        self.serve_phone_bring_in(context, call)
    }
}

/// A double as the channel hears it.
struct Heard(Arc<dyn Double>);

impl Host for Heard {
    fn space(&self) -> Option<String> {
        self.0.space()
    }

    fn answer(&self, caller: &Caller<'_>, channel: &str, call: &str) -> Option<Box<RawValue>> {
        let inbox = caller.folder.join("inbox");
        let of_the_team = AiContext {
            folder: caller.folder,
            device: caller.device,
            space: caller.space,
        };
        let reply = match channel {
            syncing::CHANNEL => {
                let context = SyncContext {
                    inbox: &inbox,
                    noted: caller.noted,
                    device: caller.device,
                    space: caller.space,
                };
                to_raw_value(&self.0.serve(&context, serde_json::from_str(call).ok()?))
            }
            team::CHANNEL => to_raw_value(
                &self
                    .0
                    .serve_ai(&of_the_team, serde_json::from_str(call).ok()?),
            ),
            bringing::CHANNEL => to_raw_value(
                &self
                    .0
                    .serve_bring_in(&of_the_team, serde_json::from_str(call).ok()?),
            ),
            _ => return None,
        };
        reply.ok()
    }
}

/// The Mac's hub, listening, with its pairing window open.
fn open_hub(folder: &Path, double: Arc<dyn Double>) -> Result<Hub, Box<dyn Error>> {
    let hub = Hub::open(HubConfig {
        folder: folder.join("hub"),
        name: "Mac de prueba".to_owned(),
        agents: Arc::new(|| Agents {
            claude: false,
            codex: false,
        }),
        clock: Arc::new(SystemTime::now),
        on_change: Arc::new(|| {}),
        host: Some(Arc::new(Heard(double))),
    })?;
    hub.open_pairing()?;
    Ok(hub)
}

/// Pairs a phone with the hub, the author confirming on the Mac, and says who it is and where the Mac is.
async fn pair_phone(hub: &Hub) -> Result<(Identity, MacTarget), Box<dyn Error>> {
    let offer = hub.view().offer.ok_or("no window")?;
    let mut payload: PairingPayload = serde_json::from_str(&offer.payload)?;
    payload.addresses = vec!["127.0.0.1".to_owned()];
    payload.tailscale = Vec::new();
    let me = Identity::generate("iPhone de prueba")?;
    let author = async {
        for _ in 0..100 {
            if hub.view().confirm.is_some() {
                hub.confirm_pairing();
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    };
    let (paired, ()) = tokio::join!(pair(&me, &payload, "iPhone de prueba"), author);
    paired?;
    let target = MacTarget {
        fingerprint: hub.fingerprint(),
        port: hub.port().ok_or("not listening")?,
        addresses: vec!["127.0.0.1".to_owned()],
    };
    Ok((me, target))
}

async fn world_with(wrap: impl FnOnce(Engine) -> Arc<dyn Double>) -> Result<World, Box<dyn Error>> {
    let (mac, phone) = (mac_side()?, phone_side()?);
    let folder = tempfile::tempdir()?;
    let hub = open_hub(folder.path(), wrap(mac.engine.clone()))?;
    let (me, target) = pair_phone(&hub).await?;
    Ok(World {
        mac,
        phone,
        hub,
        me,
        target,
        _folder: folder,
    })
}

async fn world() -> Result<World, Box<dyn Error>> {
    world_with(|engine| Arc::new(engine)).await
}

/// A world whose phone has made its first copy.
pub(crate) async fn world_synced() -> Result<World, Box<dyn Error>> {
    let world = world().await?;
    world.sync().await?;
    Ok(world)
}

impl World {
    pub(crate) async fn sync(&self) -> Result<SyncReport, SyncError> {
        self.phone
            .engine
            .sync_with_mac(&self.me, &self.target, "iPhone de prueba", &|_| {})
            .await
    }

    /// She chooses in the sheet of a text that waits, over what it shows her.
    pub(crate) fn choose(&self, path: &str, choice: SyncChoice) -> Test {
        let conflicts = self.phone.engine.sync_state()?.conflicts;
        let shown = conflicts
            .iter()
            .find(|one| one.path == path && one.note.is_none())
            .ok_or("no sheet")?;
        Ok(self
            .phone
            .engine
            .resolve_sync_conflict(path, choice, &shown.stamp)?)
    }

    /// She chooses in the sheet of a note that waits, over what it shows her.
    pub(crate) fn choose_note(&self, path: &str, id: &str, choice: SyncChoice) -> Test {
        let conflicts = self.phone.engine.sync_state()?.conflicts;
        let shown = conflicts
            .iter()
            .find(|one| one.path == path && one.note.as_ref().is_some_and(|note| note.id == id))
            .ok_or("no sheet")?;
        Ok(self
            .phone
            .engine
            .resolve_note_conflict(path, id, choice, &shown.stamp)?)
    }

    /// What the phone's engine holds of a part, saved as the author's typing would.
    fn type_in_phone(&self, paragraph: usize, text: &str) -> Test {
        use crate::text::payload::{BlockEdit, Run};
        let shown = self.phone.engine.open_branch("work", PART)?;
        let mut edits: Vec<BlockEdit> = shown
            .blocks
            .into_iter()
            .map(Block::unchanged_edit)
            .collect();
        edits[paragraph] = crate::text::payload::BlockEdit::Paragraph {
            id: Some(format!("b{paragraph}")),
            runs: vec![Run {
                text: text.to_owned(),
                bold: false,
                italic: false,
                ..Default::default()
            }],
        };
        self.phone
            .engine
            .save_branch("work", PART, edits, &shown.revision, false, None)?;
        self.phone.engine.version(Moment::Now);
        Ok(())
    }
}

/// Starts the engine of a side again, as after its app was closed.
fn start_again(side: &mut Side, phone: bool) -> Test {
    let (events, receiver) = mpsc::channel();
    side.engine = if phone {
        Engine::start_on_phone(events, || "2026-12-21T10:05:00Z".to_owned())?
    } else {
        Engine::start(events, || "2026-12-21T10:00:00Z".to_owned())?
    };
    side.engine.open_space(side.root.path());
    side._events = receiver;
    Ok(())
}

fn tree(root: &Path) -> Result<BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    fn walk(base: &Path, folder: &Path, out: &mut BTreeMap<String, Vec<u8>>) -> Test {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                walk(base, &path, out)?;
            } else {
                out.insert(
                    path.strip_prefix(base)?.to_string_lossy().into_owned(),
                    fs::read(&path)?,
                );
            }
        }
        Ok(())
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out)?;
    Ok(out)
}

/// The Mac's repository, its caches and its agent's own files stay on the Mac.
fn assert_the_macs_own_stay_on_the_mac(world: &World) {
    // The phone has a repository of its own (versions on the phone): nothing of the Mac's history is in it.
    let base = world.phone.engine.phone_base().map(|base| base.0);
    assert!(base.is_ok_and(|commit| !store::knows_commit(world.phone.root.path(), &commit)));
    for private in [".vivarium/index.sqlite", ".vivarium/agent"] {
        assert!(
            !world.phone.path(private).exists(),
            "{private} reached the phone"
        );
    }
}

/// The phone is based on the Mac's commit and holds nothing that waits.
fn assert_the_phone_is_based_on_the_mac(world: &World) -> Test {
    let (commit, files) = world.phone.engine.phone_base()?;
    assert_eq!(commit, git(world.mac.root.path(), &["rev-parse", "HEAD"])?);
    assert_eq!(files.len(), 4);
    assert_eq!(
        files.get("work/branches/part-1.md"),
        Some(&store::hash(TEXT.as_bytes()))
    );
    let state = world.phone.engine.sync_state()?;
    assert_eq!(
        (state.files, state.snapshots, state.conflicts.len()),
        (0, 0, 0)
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn the_first_copy_is_byte_exact_and_leaves_what_is_the_macs_alone() -> Test {
    let world = world().await?;
    let report = world.sync().await?;
    assert!(report.first_copy);
    assert_eq!(tree(world.phone.root.path())?, tree(world.mac.root.path())?);
    assert_eq!(world.phone.read("work/media/cover.bin")?, media());
    assert_the_macs_own_stay_on_the_mac(&world);
    assert_the_phone_is_based_on_the_mac(&world)?;
    // A second sync has nothing to say.
    let again = world.sync().await?;
    assert_eq!((again.taken, again.received, again.conflicts), (0, 0, 0));
    assert!(!again.first_copy);
    drop(world.hub);
    Ok(())
}

/// The versions the Mac lists for the part, as `time|subject`, and the logs to show when a check fails.
fn listed_versions(world: &World) -> Result<(Vec<String>, String), Box<dyn Error>> {
    let listed = store::list(
        world.mac.root.path(),
        &world.mac.path("work/branches/part-1.md"),
    )
    .ok_or("no versions")?;
    let lines: Vec<String> = listed
        .iter()
        .map(|v| format!("{}|{}", v.at, v.subject))
        .collect();
    let log = format!(
        "{}\n---\n{}\n---\n{}",
        lines.join("\n"),
        git(
            world.mac.root.path(),
            &["log", "--graph", "--format=%h %ct %s"]
        )?,
        git(
            world.mac.root.path(),
            &[
                "log",
                "--graph",
                "--format=%h %ct %s",
                "--",
                "work/branches/part-1.md"
            ]
        )?
    );
    Ok((lines, log))
}

/// The phone's versions are on the Mac, each with its own time and name.
/// The Mac lists them for the part as it lists its own, by the phone's time.
fn assert_the_phones_versions_are_on_the_mac(world: &World) -> Test {
    let (lines, log) = listed_versions(world)?;
    assert!(lines.iter().any(|l| l.ends_with("|Automática")), "{log}");
    assert!(
        lines
            .iter()
            .any(|l| l.ends_with("|Versión con nombre: Antes de la fiesta")),
        "{log}"
    );
    let manifests = fs::read_dir(world.phone.path(".vivarium/phone/versions"))?
        .filter_map(Result::ok)
        .map(|entry| fs::read(entry.path().join("manifest.json")))
        .collect::<Result<Vec<_>, _>>()?;
    for manifest in manifests {
        let manifest: serde_json::Value = serde_json::from_slice(&manifest)?;
        let at = manifest["at"].as_u64().ok_or("no time")?;
        assert!(
            lines.iter().any(|l| l.starts_with(&format!("{at}|"))),
            "the phone's time {at} is in {log}"
        );
    }
    Ok(())
}

/// The same snapshots are not sent again.
async fn assert_nothing_is_sent_twice(world: &World) -> Test {
    assert_eq!(world.phone.engine.sync_state()?.snapshots, 0);
    let count = git(world.mac.root.path(), &["rev-list", "--count", "HEAD"])?;
    world.sync().await?;
    assert_eq!(
        git(world.mac.root.path(), &["rev-list", "--count", "HEAD"])?,
        count
    );
    Ok(())
}

/// The phone's author edits the first paragraph and names that version; says the part's bytes.
fn edit_and_name_in_phone(world: &World) -> Result<Vec<u8>, Box<dyn Error>> {
    world.type_in_phone(0, "Primera frase, cambiada en el móvil.")?;
    world
        .phone
        .engine
        .save_named_version("work", PART, "Antes de la fiesta")?;
    world.phone.read("work/branches/part-1.md")
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_edit_reaches_the_mac_byte_exact_as_a_version_with_the_phones_time_and_name() -> Test
{
    let world = world_synced().await?;
    let phone_bytes = edit_and_name_in_phone(&world)?;
    let mac_before = git(world.mac.root.path(), &["rev-parse", "HEAD"])?;
    assert_eq!(world.phone.engine.sync_state()?.snapshots, 2);
    let report = world.sync().await?;
    assert_eq!(report.taken, 1);
    assert_eq!(world.mac.read("work/branches/part-1.md")?, phone_bytes);
    assert_the_phones_versions_are_on_the_mac(&world)?;
    assert_ne!(
        git(world.mac.root.path(), &["rev-parse", "HEAD"])?,
        mac_before
    );
    assert_nothing_is_sent_twice(&world).await?;
    drop(world.hub);
    Ok(())
}

/// A file the Mac removes goes from the phone.
async fn assert_a_removal_reaches_the_phone(world: &World) -> Test {
    fs::remove_file(world.mac.path("work/branches/part-2.md"))?;
    let report = world.sync().await?;
    assert_eq!(report.removed, 1);
    assert!(!world.phone.path("work/branches/part-2.md").exists());
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mac_edit_reaches_the_phone() -> Test {
    let world = world_synced().await?;
    let edited = TEXT.replace(
        "Tercera frase, la del final.",
        "Tercera frase, escrita en el Mac.",
    );
    fs::write(world.mac.path("work/branches/part-1.md"), &edited)?;
    fs::write(
        world.mac.path("work/branches/part-2.md"),
        "---\ntype: Branch\ntitle: Parte (II)\n---\n\nNueva.\n",
    )?;
    let report = world.sync().await?;
    assert_eq!(report.received, 2);
    assert_eq!(world.phone.text("work/branches/part-1.md")?, edited);
    assert_eq!(tree(world.phone.root.path())?, tree(world.mac.root.path())?);
    assert_a_removal_reaches_the_phone(&world).await?;
    drop(world.hub);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn edits_to_different_paragraphs_merge_and_both_are_kept() -> Test {
    let world = world().await?;
    world.sync().await?;
    world.type_in_phone(0, "Primera frase, del móvil.")?;
    let mac_text = TEXT.replace("la del final.", "la del Mac.");
    fs::write(world.mac.path("work/branches/part-1.md"), &mac_text)?;
    let report = world.sync().await?;
    assert_eq!(report.conflicts, 0);
    let merged = world.mac.text("work/branches/part-1.md")?;
    assert!(merged.contains("Primera frase, del móvil."), "{merged}");
    assert!(merged.contains("Tercera frase, la del Mac."), "{merged}");
    assert!(merged.contains("Segunda frase, la del medio."));
    assert_eq!(world.phone.text("work/branches/part-1.md")?, merged);
    // The merge is a commit of the work with the phone's side as its second parent.
    let parents = git(world.mac.root.path(), &["log", "-1", "--format=%P"])?;
    assert_eq!(parents.split_whitespace().count(), 2, "{parents}");
    assert_eq!(
        git(
            world.mac.root.path(),
            &["show", "HEAD:work/branches/part-1.md"]
        )?,
        merged.trim()
    );
    Ok(())
}

/// The phone holds both versions of the part, with what they started from.
fn assert_the_phone_holds_both_versions(world: &World) -> Test {
    let state = world.phone.engine.sync_state()?;
    assert_eq!(state.conflicts.len(), 1);
    let conflict = &state.conflicts[0];
    assert_eq!(conflict.path, "work/branches/part-1.md");
    assert!(conflict.has_mac && !conflict.binary);
    assert_eq!(conflict.hunks.len(), 1);
    assert_eq!(conflict.hunks[0].base, "Segunda frase, la del medio.\n");
    assert_eq!(
        conflict.hunks[0].mac,
        "Segunda frase, como la quiere el Mac.\n"
    );
    assert_eq!(
        conflict.hunks[0].phone,
        "Segunda frase, como la quiere el móvil.\n"
    );
    Ok(())
}

/// She keeps hers: it is a change like any other and goes at the next sync.
async fn assert_keeping_hers_goes_at_the_next_sync(world: &World, mine: &[u8]) -> Test {
    world.choose("work/branches/part-1.md", SyncChoice::Mine)?;
    assert!(world.phone.engine.sync_state()?.conflicts.is_empty());
    assert_eq!(world.phone.engine.sync_state()?.files, 1);
    let report = world.sync().await?;
    assert_eq!((report.taken, report.conflicts), (1, 0));
    assert_eq!(world.mac.read("work/branches/part-1.md")?, mine);
    assert_eq!(world.phone.read("work/branches/part-1.md")?, mine);
    Ok(())
}

/// The phone and the Mac each rewrite the second paragraph; says the phone's part and the Mac's part.
fn both_change_the_second_paragraph(world: &World) -> Result<(Vec<u8>, String), Box<dyn Error>> {
    world.type_in_phone(1, "Segunda frase, como la quiere el móvil.")?;
    let mine = world.phone.read("work/branches/part-1.md")?;
    let macs = TEXT.replace("la del medio.", "como la quiere el Mac.");
    fs::write(world.mac.path("work/branches/part-1.md"), &macs)?;
    Ok((mine, macs))
}

/// Neither side's text changed, and the Mac recorded for the file only its own text, which the phone will be based on once she chooses.
fn assert_neither_side_changed(world: &World, mine: &[u8], macs: &str) -> Test {
    assert_eq!(world.phone.read("work/branches/part-1.md")?, mine);
    assert_eq!(world.mac.text("work/branches/part-1.md")?, macs);
    let recorded = git(
        world.mac.root.path(),
        &["show", "HEAD:work/branches/part-1.md"],
    )?;
    assert_eq!(recorded, macs.trim_end());
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn the_same_paragraph_changed_on_both_sides_is_left_to_the_author() -> Test {
    let world = world_synced().await?;
    let (mine, macs) = both_change_the_second_paragraph(&world)?;
    let report = world.sync().await?;
    assert_eq!(report.conflicts, 1);
    assert_neither_side_changed(&world, &mine, &macs)?;
    assert_the_phone_holds_both_versions(&world)?;
    // Syncing again changes nothing and the choice is still hers.
    let again = world.sync().await?;
    assert_eq!(again.conflicts, 1);
    assert_eq!(world.mac.text("work/branches/part-1.md")?, macs);
    assert_keeping_hers_goes_at_the_next_sync(&world, &mine).await
}

#[tokio::test(flavor = "multi_thread")]
async fn choosing_the_macs_text_replaces_hers_and_nothing_more_travels() -> Test {
    let world = world_synced().await?;
    world.type_in_phone(1, "Segunda, del móvil.")?;
    let macs = TEXT.replace("la del medio.", "del Mac.");
    fs::write(world.mac.path("work/branches/part-1.md"), &macs)?;
    world.sync().await?;
    world.choose("work/branches/part-1.md", SyncChoice::Mac)?;
    assert_eq!(world.phone.text("work/branches/part-1.md")?, macs);
    let report = world.sync().await?;
    assert_eq!((report.conflicts, report.taken), (0, 0));
    assert_eq!(world.mac.text("work/branches/part-1.md")?, macs);
    assert_eq!(world.phone.engine.sync_state()?.files, 0);
    Ok(())
}

/// What the phone asks for a Mac that knows nothing of paths but the rules.
async fn ask(world: &World, call: Call) -> Result<Reply, Box<dyn Error>> {
    let mut session = world.phone.engine.session(&world.me, &world.target).await?;
    Ok(session.call(call).await?)
}

fn begin_with(path: &str, hash: &str) -> Begin {
    Begin {
        base_commit: String::new(),
        base: BTreeMap::new(),
        snapshots: Vec::new(),
        changed: vec![FileState {
            path: path.to_owned(),
            hash: Some(hash.to_owned()),
            size: 3,
        }],
        later: Vec::new(),
        places: Vec::new(),
        device: "iPhone".to_owned(),
        id: String::new(),
    }
}

/// Paths that leave the space, or are no business of a phone's, are refused whatever the request.
async fn assert_paths_outside_are_refused(world: &World, hash: &str) -> Test {
    for path in [
        "../escape.md",
        "/etc/escape.md",
        "work/../../x.md",
        ".git/config",
        ".vivarium/phone/base.json",
        "a//b.md",
        "work/.hidden.md",
    ] {
        let reply = ask(
            world,
            Call::Sync {
                begin: begin_with(path, hash),
            },
        )
        .await?;
        assert_eq!(reply, Reply::refused("path"), "{path}");
        let read = ask(
            world,
            Call::Read {
                path: path.to_owned(),
                offset: 0,
                base: None,
            },
        )
        .await?;
        assert_eq!(read, Reply::refused("path"), "{path}");
    }
    Ok(())
}

/// A link in the space is neither read nor followed when something is written below it.
async fn assert_links_are_not_followed(world: &World, outside: &Path, hash: &str) -> Test {
    let read = ask(
        world,
        Call::Read {
            path: "work/leak.md".to_owned(),
            offset: 0,
            base: None,
        },
    )
    .await?;
    assert_eq!(read, Reply::refused("path"));
    let mut session = world.phone.engine.session(&world.me, &world.target).await?;
    let put = Call::Put {
        hash: hash.to_owned(),
        offset: 0,
        total: 3,
        data: base64::encode(b"abc"),
    };
    assert!(matches!(
        session.call(put).await?,
        Reply::Stored { have: 3, .. }
    ));
    let reply = session
        .call(Call::Sync {
            begin: begin_with("work/link/evil.md", hash),
        })
        .await?;
    assert!(matches!(reply, Reply::Merged { .. }), "{reply:?}");
    assert!(
        !outside.join("evil.md").exists(),
        "a file was written through a link"
    );
    assert_eq!(fs::read_to_string(outside.join("secret.md"))?, "fuera");
    Ok(())
}

/// Sizes are bounded.
async fn assert_sizes_are_bounded(world: &World) -> Test {
    let mut session = world.phone.engine.session(&world.me, &world.target).await?;
    let big = Call::Put {
        hash: store::hash(b"x"),
        offset: 0,
        total: 65 * 1024 * 1024,
        data: base64::encode(b"x"),
    };
    assert_eq!(session.call(big).await?, Reply::refused("bad"));
    let wrong = Call::Put {
        hash: store::hash(b"not this"),
        offset: 0,
        total: 3,
        data: base64::encode(b"abc"),
    };
    assert_eq!(session.call(wrong).await?, Reply::refused("bad"));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn paths_that_leave_the_space_are_refused_on_the_mac() -> Test {
    let world = world_synced().await?;
    let outside = tempfile::tempdir()?;
    fs::write(outside.path().join("secret.md"), "fuera")?;
    std::os::unix::fs::symlink(outside.path(), world.mac.path("work/link"))?;
    std::os::unix::fs::symlink(
        outside.path().join("secret.md"),
        world.mac.path("work/leak.md"),
    )?;
    let hash = store::hash(b"abc");
    assert_paths_outside_are_refused(&world, &hash).await?;
    assert_links_are_not_followed(&world, outside.path(), &hash).await?;
    assert_sizes_are_bounded(&world).await
}

/// A Mac that says what a hostile one would.
struct Hostile;

impl Double for Hostile {
    fn serve(&self, _: &SyncContext<'_>, call: Call) -> Reply {
        let file = |path: &str| FileState {
            path: path.to_owned(),
            hash: Some(store::hash(b"x")),
            size: 1,
        };
        match call {
            Call::Sync { .. } => Reply::Merged {
                merged: Box::new(Merged {
                    files: vec![
                        file("../evil.md"),
                        file("/tmp/evil.md"),
                        file(".git/config"),
                        file("work/ok.md"),
                    ],
                    ..Default::default()
                }),
            },
            Call::Read { .. } => Reply::Chunk {
                path: String::new(),
                total: 1,
                offset: 0,
                data: base64::encode(b"x"),
            },
            Call::Put { hash, total, .. } => Reply::Stored { hash, have: total },
            Call::NoteDigests => Reply::NoteDigests {
                parts: [("../evil.md".to_owned(), store::hash(b"x"))].into(),
            },
            Call::Notes { .. } | Call::Took { .. } | Call::Trash { .. } => Reply::refused("bad"),
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn paths_that_leave_the_space_are_refused_on_the_phone() -> Test {
    let world = world_with(|_| Arc::new(Hostile)).await?;
    let report = world.sync().await?;
    assert_eq!(report.received, 1, "only the plain path was written");
    assert_eq!(world.phone.text("work/ok.md")?, "x");
    let parent = world.phone.root.path().parent().ok_or("no parent")?;
    assert!(!parent.join("evil.md").exists());
    assert!(!Path::new("/tmp/evil.md").exists());
    assert_ne!(fs::read(world.phone.path(".git/config"))?, b"x");
    Ok(())
}

/// A Mac that stops answering at one step, as a dropped connection does.
struct Stalls {
    inner: Engine,
    when: fn(&Call) -> bool,
    after: usize,
    seen: AtomicUsize,
    stalled: Arc<AtomicBool>,
}

/// A world whose Mac stops answering once, and what says that it has.
async fn world_that_stalls(
    when: fn(&Call) -> bool,
    after: usize,
) -> Result<(World, Arc<AtomicBool>), Box<dyn Error>> {
    let stalled = Arc::new(AtomicBool::new(false));
    let host = |inner| {
        Arc::new(Stalls {
            inner,
            when,
            after,
            seen: AtomicUsize::new(0),
            stalled: Arc::clone(&stalled),
        }) as Arc<dyn Double>
    };
    Ok((world_with(host).await?, Arc::clone(&stalled)))
}

impl Double for Stalls {
    fn serve(&self, context: &SyncContext<'_>, call: Call) -> Reply {
        if (self.when)(&call) && self.seen.fetch_add(1, Ordering::SeqCst) == self.after {
            self.stalled.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_secs(2));
        }
        self.inner.serve(context, call)
    }
}

/// Starts a sync and drops it once the Mac has stopped answering.
async fn cut_short(world: &World, stalled: &AtomicBool) -> Result<(), Box<dyn Error>> {
    let stops = async {
        while !stalled.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    tokio::select! {
        done = world.sync() => Err(format!("the sync was meant to be cut short: {done:?}").into()),
        () = stops => Ok(()),
    }
}

/// Every file the phone has is whole, and it counts as held by both the ones it has and no other.
fn assert_the_phone_is_whole_and_counts_what_it_has(world: &World) -> Test {
    let (_, base) = world.phone.engine.phone_base()?;
    let there = tree(world.phone.root.path())?;
    for (path, bytes) in &there {
        assert_eq!(bytes, &world.mac.read(path)?, "{path} is half written");
        assert_eq!(base.get(path), Some(&store::hash(bytes)), "{path}");
    }
    assert_eq!(base.len(), there.len());
    assert!(there.len() < 4, "the copy was cut");
    assert_eq!(tree(world.mac.root.path())?.len(), 4);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_connection_dropped_while_receiving_leaves_both_sides_whole_and_the_next_sync_finishes()
-> Test {
    let (world, stalled) = world_that_stalls(|call| matches!(call, Call::Read { .. }), 3).await?;
    cut_short(&world, &stalled).await?;
    assert_the_phone_is_whole_and_counts_what_it_has(&world)?;
    tokio::time::sleep(Duration::from_secs(2)).await;
    world.sync().await?;
    assert_eq!(tree(world.phone.root.path())?, tree(world.mac.root.path())?);
    assert_eq!(
        world.phone.engine.phone_base()?.0,
        git(world.mac.root.path(), &["rev-parse", "HEAD"])?
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_connection_dropped_while_sending_resumes_and_the_mac_took_nothing_half() -> Test {
    let (world, stalled) = world_that_stalls(|call| matches!(call, Call::Put { .. }), 1).await?;
    world.sync().await?;
    // A picture bigger than one piece, changed on the phone.
    let mut changed = media();
    changed[10] ^= 0xff;
    changed[400_000] ^= 0xff;
    fs::write(world.phone.path("work/media/cover.bin"), &changed)?;
    let before = tree(world.mac.root.path())?;
    cut_short(&world, &stalled).await?;
    assert_eq!(
        tree(world.mac.root.path())?,
        before,
        "the Mac took nothing half"
    );
    tokio::time::sleep(Duration::from_secs(2)).await;
    let report = world.sync().await?;
    assert_eq!(report.taken, 1);
    assert_eq!(world.mac.read("work/media/cover.bin")?, changed);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_phone_keeps_for_itself_never_enters_the_macs_history() -> Test {
    let world = world().await?;
    world.sync().await?;
    world.type_in_phone(2, "Tercera, del móvil.")?;
    world.sync().await?;
    assert!(world.phone.path(".vivarium/phone/base.json").exists());
    assert!(!world.mac.path(".vivarium/phone").exists());
    let everything = git(
        world.mac.root.path(),
        &["log", "--all", "--name-only", "--format="],
    )?;
    assert!(!everything.contains(".vivarium"), "{everything}");
    // Even when something puts it there, no version of the Mac records it.
    write_all(
        world.mac.root.path(),
        &[(".vivarium/phone/base.json", b"{}".to_vec())],
    )?;
    let saved = store::SavedFile::new(&world.mac.path(".vivarium/phone/base.json"), b"{}".to_vec());
    assert_eq!(
        store::record_batch(world.mac.root.path(), &[saved], false).0,
        store::Outcome::Nothing
    );
    Ok(())
}

/// Once she stops typing on the Mac, the same change goes in.
async fn assert_the_change_goes_in_once_she_stops(world: &World) -> Test {
    let mine = world.phone.read("work/branches/part-1.md")?;
    world.mac.engine.close_work();
    let report = world.sync().await?;
    assert_eq!((report.taken, report.conflicts), (1, 0));
    assert_eq!(world.mac.read("work/branches/part-1.md")?, mine);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_part_open_on_the_mac_with_text_being_typed_waits_and_is_not_a_conflict() -> Test {
    let world = world_synced().await?;
    // The author is typing in the part on the Mac; what she typed is not in the file yet.
    world.mac.engine.open_branch("work", PART)?;
    world.mac.engine.still_typing();
    world.type_in_phone(0, "Primera frase, del móvil.")?;
    let before = world.mac.read("work/branches/part-1.md")?;
    let report = world.sync().await?;
    // It was asked about as a conflict: but only the phone changed the part, and it may well join with what she is typing.
    assert_eq!((report.taken, report.conflicts, report.left), (0, 0, 1));
    assert_eq!(world.mac.read("work/branches/part-1.md")?, before);
    assert!(
        world
            .phone
            .text("work/branches/part-1.md")?
            .contains("del móvil")
    );
    assert_the_change_goes_in_once_she_stops(&world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_text_the_mac_changed_outside_vivarium_is_in_the_history_the_phone_is_based_on() -> Test {
    let world = world().await?;
    world.sync().await?;
    let edited = TEXT.replace("la del final.", "la del Mac.");
    fs::write(world.mac.path("work/branches/part-1.md"), &edited)?;
    world.sync().await?;
    // Both change the same line afterwards: the conflict shows that line only, not the whole file.
    world.type_in_phone(2, "Tercera frase, la del móvil.")?;
    fs::write(
        world.mac.path("work/branches/part-1.md"),
        edited.replace("la del Mac.", "otra vez del Mac."),
    )?;
    let report = world.sync().await?;
    assert_eq!(report.conflicts, 1);
    let state = world.phone.engine.sync_state()?;
    let hunks = &state.conflicts[0].hunks;
    assert_eq!(hunks.len(), 1);
    assert_eq!(hunks[0].base, "Tercera frase, la del Mac.\n");
    Ok(())
}

/// A new tree with a Zeed, one root accepted and one discarded: its work starts with a decision log of its own.
pub(crate) fn a_new_tree() -> TreeDraft {
    use crate::tree::draft::{RootIdea, RootIdeaCard, TreeDetails, Zeed};
    let card = |type_id: &str, name: &str, decision| RootIdeaCard {
        idea: RootIdea {
            by: None,
            type_id: type_id.to_owned(),
            name: name.to_owned(),
            description: "Una descripción.".to_owned(),
        },
        decision,
    };
    TreeDraft {
        id: "nuevo".to_owned(),
        details: TreeDetails {
            name: "Las noches largas".to_owned(),
            kit_id: "long-form-narrative".to_owned(),
            form: "serial".to_owned(),
            levels: None,
        },
        zeed: Zeed {
            premise: "Una farera se queda en el faro.".to_owned(),
            ..crate::tree::draft::Zeed::default()
        },
        turns: Vec::new(),
        authored: vec!["premise".to_owned()],
        roots: vec![
            card("Character", "La abuela", RootDecision::Accepted),
            card("Place", "El faro", RootDecision::Discarded),
        ],
        saved: None,
    }
}

/// The new tree's files are byte for byte the same on the Mac and on the phone, and the Mac's history holds them all.
fn assert_the_mac_recorded_the_tree(world: &World) -> Test {
    for file in [
        "index.md",
        "zeed.md",
        "outline.md",
        "roots/characters/la-abuela.md",
    ] {
        let path = format!("las-noches-largas/{file}");
        assert_eq!(world.mac.read(&path)?, world.phone.read(&path)?, "{path}");
    }
    let recorded = git(
        world.mac.root.path(),
        &["ls-tree", "-r", "--name-only", "HEAD"],
    )?;
    assert!(recorded.contains("las-noches-largas/zeed.md"), "{recorded}");
    let left = git(
        world.mac.root.path(),
        &["status", "--porcelain", "--", "las-noches-largas"],
    )?;
    assert_eq!(left, "", "the Mac recorded every file of the tree");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tree_created_on_the_phone_reaches_the_mac_with_its_files_and_is_recorded_there() -> Test
{
    let world = world_synced().await?;
    world.phone.engine.create_tree(&a_new_tree())?;
    // The phone keeps the version of the creation, decision log included, as a snapshot of its own.
    assert!(
        world
            .phone
            .path("las-noches-largas/.vivarium/decisions.jsonl")
            .exists()
    );
    assert_eq!(world.phone.engine.sync_state()?.snapshots, 1);
    assert_eq!(world.sync().await?.conflicts, 0);
    assert_the_mac_recorded_the_tree(&world)?;
    // What never travels stays on the phone, and nothing waits to be sent again. The work's hidden folder on the Mac holds only the
    // decision log its own engine wrote from what she decided (the Mac's record, 2026-12-21).
    let hidden: Vec<_> = std::fs::read_dir(world.mac.path("las-noches-largas/.vivarium"))?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<Result<_, _>>()?;
    assert_eq!(hidden, ["decisions.jsonl"]);
    let state = world.phone.engine.sync_state()?;
    assert_eq!((state.files, state.snapshots), (0, 0));
    Ok(())
}

mod choices;
mod copy;
mod cuts;
mod formats;
mod history;
mod left_out;
pub(crate) mod lossy;
mod model;
mod moves;
mod notes;
mod rounds;
mod start_over;
mod trees;
mod waiting;
/// Asks the Mac's team one thing, as the phone's screens do.
async fn ask_ai(world: &World, call: AiCall, sync_first: bool) -> Result<AiReply, SyncError> {
    world
        .phone
        .engine
        .ask_mac(
            &world.me,
            &world.target,
            "iPhone de prueba",
            call,
            sync_first,
        )
        .await
}

mod arrived;
mod close;
mod desk;
mod quit;
mod room;
mod second;
mod space;
mod talks;
