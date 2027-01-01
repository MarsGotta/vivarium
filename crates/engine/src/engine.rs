use std::io;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicU64;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, Weak};

use vivarium_core::Kit;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::trouble_log::Offset;
use crate::bring_in::event::BringInEvent;
use crate::cloud::api::{Answered, CloudKeys, Runtime};
use crate::cloud::event::CloudEvent;
use crate::documents::api::outline_edit::OutlineUndo;
use crate::documents::space_documents::OpenSpaceDocument;
use crate::kit::{KitData, VoiceKind, default_kit};
use crate::language::Speller;
use crate::language::event::LanguageEvent;
use crate::library::api::space::Library;
use crate::library::event::LibraryEvent;
use crate::library::space::Launch;
use crate::phone::api::host::ai::PhoneAi;
use crate::phone::outbox::Outbox;
use crate::phone::space::SpaceGate;
use crate::roots;
use crate::roots::event::RootsEvent;
use crate::roots::templates::TemplatesUndo;
use crate::search::work_search::Memory;
use crate::store::undo::Journal;
use crate::store::{self, Directory, Store, layout};
use crate::story::api::views::ViewsSeen;
use crate::story::api::work_index::{self, CurrentWork};
use crate::story::event::StoryEvent;
use crate::story::kept_reads::Kept;
use crate::team::api::service::WorkServer;
use crate::team::event::TeamEvent;
use crate::team::review::Held;
use crate::team::{assistants, tools};
use crate::tree::api::level_undo::LevelUndo;
use crate::voice::api::written::VoiceWork;
use crate::voice::edits::Steps;
use crate::writing::api::{outside, outside_files, recorder};
use crate::writing::event::WritingEvent;
use crate::writing::open_part::{Open, not_open};
use crate::writing::outside_files::Watched;

/// What the engine tells the app about, through the one channel the app hands it at startup: each domain says its own.
#[derive(Debug, Clone)]
pub enum EngineEvent {
    Writing(WritingEvent),
    Team(TeamEvent),
    Story(StoryEvent),
    Roots(RootsEvent),
    Cloud(CloudEvent),
    Library(LibraryEvent),
    Language(LanguageEvent),
    BringIn(BringInEvent),
}

impl From<WritingEvent> for EngineEvent {
    fn from(event: WritingEvent) -> EngineEvent {
        EngineEvent::Writing(event)
    }
}

impl From<TeamEvent> for EngineEvent {
    fn from(event: TeamEvent) -> EngineEvent {
        EngineEvent::Team(event)
    }
}

impl From<StoryEvent> for EngineEvent {
    fn from(event: StoryEvent) -> EngineEvent {
        EngineEvent::Story(event)
    }
}

impl From<RootsEvent> for EngineEvent {
    fn from(event: RootsEvent) -> EngineEvent {
        EngineEvent::Roots(event)
    }
}

impl From<CloudEvent> for EngineEvent {
    fn from(event: CloudEvent) -> EngineEvent {
        EngineEvent::Cloud(event)
    }
}

impl From<LibraryEvent> for EngineEvent {
    fn from(event: LibraryEvent) -> EngineEvent {
        EngineEvent::Library(event)
    }
}

impl From<LanguageEvent> for EngineEvent {
    fn from(event: LanguageEvent) -> EngineEvent {
        EngineEvent::Language(event)
    }
}

impl From<BringInEvent> for EngineEvent {
    fn from(event: BringInEvent) -> EngineEvent {
        EngineEvent::BringIn(event)
    }
}

pub(crate) struct State {
    pub(crate) launch: Launch,
    pub(crate) library: Library,
    pub(crate) open: Option<Open>,
    /// The root whose page is open, as its text was last opened or saved: its blocks are named as the page names them. Nothing else
    /// that is written, in it or in another root, takes its place.
    pub(crate) open_root: Option<roots::OpenRoot>,
    /// The document of the space the editor holds open, whose blocks the editor's edits name.
    pub(crate) space_open: Option<OpenSpaceDocument>,
    /// The texts of the open work, watched for what other programs do to them. None on the phone, which has no other program there.
    pub(crate) outside: Option<Watched>,
    /// The last move of the Escaleta, which «Deshacer» takes back.
    pub(crate) outline_undo: Option<OutlineUndo>,
    /// The last change of a tree's levels, which «Deshacer» takes back.
    pub(crate) level_undo: Option<LevelUndo>,
    /// Her last answer to a question of the copy, which «Deshacer» takes back.
    pub(crate) answered: Option<Answered>,
    /// The last change to templates, or to a root's template, which «Deshacer» takes back.
    pub(crate) templates_undo: Option<TemplatesUndo>,
    pub(crate) store: Store,
    /// What the notebook's pages changed and can still take back.
    pub(crate) journal: Journal,
    /// The closes whose version is being recorded, or was, by their id: their proposals take no decision from then on.
    pub(crate) closing: std::collections::BTreeSet<String>,
    /// The second readings made since the app opened, by the part they read.
    pub(crate) second_readings: Held,
    /// What ⌘Z can put back in the author's voice, from this run of the app.
    pub(crate) voice_steps: Steps,
    /// What a sync could not move because she has it open, by the phone that moved it: it moves when she closes the work or quits.
    pub(crate) to_move: std::collections::BTreeMap<PathBuf, Vec<(String, String)>>,
}

impl State {
    /// The engine as it starts: nothing is open.
    pub(crate) fn at_start() -> State {
        State {
            launch: Launch::None,
            library: Library::default(),
            open: None,
            open_root: None,
            templates_undo: None,
            space_open: None,
            outside: None,
            journal: Journal::default(),
            outline_undo: None,
            level_undo: None,
            answered: None,
            store: Store::default(),
            closing: std::collections::BTreeSet::new(),
            second_readings: Held::new(),
            voice_steps: Steps::default(),
            to_move: std::collections::BTreeMap::new(),
        }
    }

    pub(crate) fn root(&self) -> Result<&Path, EngineError> {
        match &self.launch {
            Launch::Space(root) => Ok(root),
            _ => Err(EngineError::NotASpace),
        }
    }

    pub(crate) fn work(&self, work_id: &str) -> Result<PathBuf, EngineError> {
        layout::work_dir(self.root()?, work_id)
            .ok_or_else(|| EngineError::NotFound(work_id.to_owned()))
    }

    /// The text in the editor, when it is this one.
    pub(crate) fn opened(&self, work_id: &str, branch_id: &str) -> Result<&Open, EngineError> {
        let open = self.open.as_ref();
        open.filter(|open| open.is(work_id, branch_id))
            .ok_or_else(not_open)
    }

    /// The text in the editor, when it is this one, to be changed, and the store its changes go through.
    pub(crate) fn editing(
        &mut self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<(&mut Open, &mut Store), EngineError> {
        let open = self.open.as_mut();
        let open = open
            .filter(|open| open.is(work_id, branch_id))
            .ok_or_else(not_open)?;
        Ok((open, &mut self.store))
    }
}

/// The engine's state, held. Whoever asks for it holds the files of no work yet: a test says so.
pub(crate) fn lock_state(state: &Mutex<State>) -> MutexGuard<'_, State> {
    store::review::assert_none_held();
    lock(state)
}

/// A work while a command changes it: the engine's state and, over it, the files of the work, which are the first to be let go.
/// One cannot be let go without the other.
pub(crate) struct Hold<'engine> {
    _files: store::review::Files,
    state: MutexGuard<'engine, State>,
    work: Directory,
}

impl Hold<'_> {
    pub(crate) fn parts(&mut self) -> (&mut State, &Directory) {
        (&mut self.state, &self.work)
    }
}

/// The engine: the author space on disk, the works and branches in it, and the way text is saved. A copy of it is the same engine.
#[derive(Clone)]
pub struct Engine(Arc<Inner>);

impl Deref for Engine {
    type Target = Inner;

    fn deref(&self) -> &Inner {
        &self.0
    }
}

/// The engine as a thread that waits holds it: it keeps nothing of the engine alive.
pub(crate) struct WeakEngine(Weak<Inner>);

impl WeakEngine {
    pub(crate) fn engine(&self) -> Option<Engine> {
        self.0.upgrade().map(Engine)
    }
}

/// Sends a folder to the Trash and says where it is now.
pub type Trash = Box<dyn Fn(&Path) -> io::Result<PathBuf> + Send + Sync>;

/// What the machine under the engine does for it, handed over by the app that runs it. What is not handed over is done without:
/// the phone has no Trash and asks its own spelling checker.
#[derive(Default)]
pub struct Services {
    /// Where the keys of a copy are kept: without it, a copy that needs one cannot be connected.
    pub keys: Option<Arc<dyn CloudKeys>>,
    /// Without it no tree is sent to the Trash, neither from here nor for a paired phone.
    pub trash: Option<Trash>,
    /// Without it nothing is checked, and a misspelt word put right is not told from another change.
    pub speller: Option<Speller>,
    /// The author's time zone. Without it the assistants are told every moment's day by the offset of today.
    pub zone: Option<Offset>,
}

/// What every copy of the engine shares.
pub struct Inner {
    pub(crate) state: Arc<Mutex<State>>,
    pub(crate) mention_work: CurrentWork,
    /// Held while a version is recorded, so that two recordings never meet.
    pub(crate) recording: Arc<Mutex<()>>,
    /// What each work's «Vistas» has had since the app opened: looking at a work writes nothing to it.
    pub(crate) views_seen: ViewsSeen,
    pub(crate) events: Sender<EngineEvent>,
    /// The kit a work that names none is read as; each work's own is `kit_for`.
    pub(crate) kit: Arc<Kit>,
    pub(crate) voice_kind: VoiceKind,
    /// What the voice last read of the works of the space, kept until one of their files changes.
    pub(crate) voice_works: Kept<Arc<Vec<VoiceWork>>>,
    /// The Mac's own spelling checker, once the app hands it over.
    pub(crate) speller: OnceLock<Speller>,
    /// The Mac's Trash, once the app hands it over: what a phone's «Eliminar…» is carried out with.
    pub(crate) trash: OnceLock<Trash>,
    pub(crate) zone: OnceLock<Offset>,
    /// The listener is outside the state, so that stopping it can wait for writes that need the state.
    pub(crate) server: Mutex<WorkServer>,
    pub(crate) now: tools::Now,
    pub(crate) programs: Arc<assistants::Programs>,
    /// The folders whose conversion is running in this process.
    pub(crate) migrating: Mutex<std::collections::BTreeSet<String>>,
    /// Held while a phone is answered, so that no other space is opened under the answer.
    pub(crate) space_gate: SpaceGate,
    /// Whether this engine runs on the phone: the space keeps its versions as files and no process is started.
    pub(crate) phone: bool,
    /// On the Mac: the runs it follows for phones.
    pub(crate) phone_ai: Arc<PhoneAi>,
    /// On the phone: what waits for the Mac, and what came from it.
    pub(crate) outbox: Outbox,
    /// How many times the author has cancelled saving a whole work.
    pub(crate) book_cancels: AtomicU64,
    /// Held while the changes of a card are applied or taken back, so that two answers never run together.
    pub(crate) applying: Mutex<()>,
    /// What the searches of the work keep between them.
    pub(crate) search: Memory,
    /// The copy in the cloud: what it is doing and who talks to it.
    pub(crate) cloud: Runtime,
}

impl Engine {
    /// Starts the engine with the app's event channel and ISO 8601 clock.
    ///
    /// # Errors
    /// When the kit data is unreadable or a watcher thread cannot start.
    pub fn start(
        events: Sender<EngineEvent>,
        now: impl Fn() -> String + Send + Sync + 'static,
    ) -> Result<Engine, EngineError> {
        Engine::starting(events, now, false)
    }

    /// Starts the engine for the phone and tablet: it saves as the desktop does, but the version history is kept as files in the
    /// space (a snapshot and its manifest) and no process is ever started for it.
    ///
    /// # Errors
    /// When the kit data is unreadable or a watcher thread cannot start.
    pub fn start_on_phone(
        events: Sender<EngineEvent>,
        now: impl Fn() -> String + Send + Sync + 'static,
    ) -> Result<Engine, EngineError> {
        Engine::starting(events, now, true)
    }

    fn starting(
        events: Sender<EngineEvent>,
        now: impl Fn() -> String + Send + Sync + 'static,
        phone: bool,
    ) -> Result<Engine, EngineError> {
        let KitData { kit, voice, .. } = default_kit()?;
        let state = Arc::new(Mutex::new(State::at_start()));
        let recording = Arc::new(Mutex::new(()));
        let mention_work = work_index::watch(events.clone())?;
        let now: tools::Now = Arc::new(now);
        outside::start(&state, &recording, &events, &now)?;
        recorder::start(&state, &recording, &events)?;
        outside_files::start(&state, &recording, &events, &now)?;
        let engine = Engine(Arc::new(Inner {
            state,
            mention_work,
            recording,
            views_seen: ViewsSeen::default(),
            events,
            kit: Arc::new(kit),
            voice_kind: voice,
            voice_works: Kept::default(),
            speller: OnceLock::new(),
            book_cancels: AtomicU64::default(),
            applying: Mutex::default(),
            trash: OnceLock::new(),
            zone: OnceLock::new(),
            server: Mutex::default(),
            now,
            programs: Arc::default(),
            migrating: Mutex::default(),
            space_gate: SpaceGate::default(),
            phone,
            phone_ai: Arc::default(),
            outbox: Outbox::default(),
            search: Memory::default(),
            cloud: Runtime::default(),
        }));
        engine.watch_quiet_chats();
        engine.hear_claude();
        Ok(engine)
    }

    /// Takes what the app hands over. The Trash and the checker are the first handed; the keys may be handed again.
    pub fn hand_services(&self, services: Services) {
        if let Some(keys) = services.keys {
            self.keep_keys_in(keys);
        }
        if let Some(trash) = services.trash {
            drop(self.trash.set(trash));
        }
        if let Some(speller) = services.speller {
            drop(self.speller.set(speller));
        }
        if let Some(zone) = services.zone {
            self.zone.get_or_init(|| zone);
        }
    }

    /// Says it to whoever listens to the engine, if somebody still does.
    pub(crate) fn tell(&self, event: impl Into<EngineEvent>) {
        let _ = self.events.send(event.into());
    }

    /// The day on the author's calendar, by the engine's clock: the one every record of hers is dated with.
    pub(crate) fn today(&self) -> String {
        (self.now)().chars().take(10).collect()
    }

    /// The engine for a thread that waits.
    pub(crate) fn weak(&self) -> WeakEngine {
        WeakEngine(Arc::downgrade(&self.0))
    }

    /// Stops the listener, drains its writes and records the last version before quitting.
    pub fn shutdown(&self) {
        self.sessions_end_at_quit();
        self.programs.stop();
        self.close_work();
        self.programs.wait();
    }

    /// The engine's state, for as long as the answer lives. No command holds it while an assistant is asked, nor while git records
    /// what the author does as she writes.
    pub(crate) fn state(&self) -> MutexGuard<'_, State> {
        lock_state(&self.state)
    }

    /// What a command holds to change the files of a work.
    pub(crate) fn hold(&self, work_id: &str) -> Result<Hold<'_>, EngineError> {
        let state = self.state();
        let work = Directory::open(&state.work(work_id)?)?;
        let files = store::review::lock_at(&work)?;
        Ok(Hold {
            _files: files,
            state,
            work,
        })
    }

    pub(crate) fn root(&self) -> Result<PathBuf, EngineError> {
        self.state().root().map(Path::to_path_buf)
    }

    pub(crate) fn work(&self, work_id: &str) -> Result<PathBuf, EngineError> {
        self.state().work(work_id)
    }
}
