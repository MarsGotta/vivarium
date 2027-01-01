//! One Claude Code process per open conversation. It starts with the conversation's first question and
//! answers the next ones on its stdin, so a later message pays no start. Every closed task (a review, a
//! check, the close of a part) keeps running turn by turn.
//!
//! Vivarium's own transcript stays the only source: a process that dies, grows too large or has missed a
//! turn is replaced by one that starts from the transcript, and a process that cannot start leaves the
//! message to today's turn-by-turn run. Only processes this module started are ever ended.

mod process;
mod session;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio_util::sync::CancellationToken;

use crate::base::locks::lock;
use crate::team::assistants::ask::{Follows, Reply, Turn};
use crate::team::assistants::claude::chat::unready;
use crate::team::assistants::claude::{self, Claude};
use crate::team::assistants::pulse::Pulse;
use crate::team::assistants::reply::ChatOutput;
use crate::team::chat::{ChatStage, Scope};
use crate::team::tools::Vivarium;

/// A conversation that nobody writes in for this long loses its process.
const IDLE: Duration = Duration::from_secs(15 * 60);

/// Where Claude Code is and the `PATH` to run it with.
#[derive(Clone)]
pub(crate) struct Launch {
    pub(super) program: PathBuf,
    pub(super) path: OsString,
    /// The app's cache folder, where the file of a process's fixed layer waits.
    pub(super) cache: Option<PathBuf>,
    pub(super) pulse: Pulse,
}

impl Launch {
    pub(super) fn new(program: PathBuf, path: &OsStr) -> Self {
        Self {
            program,
            path: path.to_owned(),
            cache: None,
            pulse: Pulse::default(),
        }
    }

    /// Where its files wait, and whom its signs of life are told to.
    pub(super) fn caching(mut self, cache: Option<&Path>, pulse: &Pulse) -> Self {
        self.cache = cache.map(Path::to_owned);
        self.pulse = pulse.clone();
        self
    }
}

/// What a reply tells the turn that waits for it.
pub(super) enum Event {
    Output(Owned),
    /// The reply ended. `None`: no process could answer it.
    End(Option<ChatStage>),
}

/// A `ChatOutput` that can cross threads.
pub(super) enum Owned {
    Connected(Option<String>),
    Text(String),
    ResultText(String),
    ResetAt(Option<u64>),
    Unknown(Vec<String>),
    Restart,
}

impl Owned {
    pub(super) fn new(output: ChatOutput<'_>) -> Self {
        match output {
            ChatOutput::Connected(model) => Self::Connected(model.map(str::to_owned)),
            ChatOutput::Text(text) => Self::Text(text.to_owned()),
            ChatOutput::ResultText(text) => Self::ResultText(text.to_owned()),
            ChatOutput::ResetAt(at) => Self::ResetAt(at),
            ChatOutput::Unknown(tools) => Self::Unknown(tools),
            ChatOutput::Restart => Self::Restart,
        }
    }

    fn lend(&self) -> ChatOutput<'_> {
        match self {
            Self::Connected(model) => ChatOutput::Connected(model.as_deref()),
            Self::Text(text) => ChatOutput::Text(text),
            Self::ResultText(text) => ChatOutput::ResultText(text),
            Self::ResetAt(at) => ChatOutput::ResetAt(*at),
            Self::Unknown(tools) => ChatOutput::Unknown(tools.clone()),
            Self::Restart => ChatOutput::Restart,
        }
    }
}

pub(super) struct Job {
    launch: Launch,
    server: Vivarium,
    /// What a process that answers it has to have been started with.
    layer: u64,
    scope: Arc<Scope>,
    /// What it is told: the whole conversation, for a process that starts here.
    turn: Turn,
    follows: Follows,
    stop: CancellationToken,
    events: UnboundedSender<Event>,
}

enum Command {
    Turn(Box<Job>),
    Close,
}

/// What the registry knows of a session without asking its thread.
#[derive(Default)]
struct Shared {
    /// The turn the process last answered and what it was started with, while it is there to be asked the
    /// next one.
    covered: Mutex<Option<(String, u64)>>,
}

struct Session {
    commands: UnboundedSender<Command>,
    shared: Arc<Shared>,
    thread: JoinHandle<()>,
}

#[derive(Default)]
struct Registry {
    open: HashMap<Name, Session>,
    /// Sessions told to close, whose threads are joined when the app quits.
    retired: Vec<JoinHandle<()>>,
}

/// What the engine does when a conversation's process ends because nobody wrote in it: the work and the
/// conversation it was.
pub(crate) type IdleEnd = Arc<dyn Fn(&str, &str) + Send + Sync>;

pub(crate) struct Sessions {
    idle: Duration,
    quit: CancellationToken,
    registry: Mutex<Registry>,
    /// Told when a process ends because its conversation went quiet: that is a natural close too.
    idle_end: Arc<Mutex<Option<IdleEnd>>>,
}

impl Default for Sessions {
    fn default() -> Self {
        Self::new(idle())
    }
}

/// Debug builds only: a journey cannot wait a quarter of an hour.
fn idle() -> Duration {
    #[cfg(debug_assertions)]
    if let Some(seconds) = std::env::var("VIVARIUM_CHAT_IDLE_SECS")
        .ok()
        .and_then(|seconds| seconds.parse().ok())
    {
        return Duration::from_secs(seconds);
    }
    IDLE
}

/// What stays the same from one question to the next, for a process to go on: the words of the work, the
/// stable layer of the system prompt and the model flags.
fn fingerprint(server: &Vivarium, system: Option<&str>, tuning: &[String]) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    server.words().hash(&mut hasher);
    system.hash(&mut hasher);
    tuning.hash(&mut hasher);
    hasher.finish()
}

/// The work and the conversation a process is of.
type Name = (String, String);

fn key(work: &str, conversation: &str) -> Name {
    (work.to_owned(), conversation.to_owned())
}

impl Sessions {
    pub(crate) fn new(idle: Duration) -> Self {
        Self {
            idle,
            quit: CancellationToken::new(),
            registry: Mutex::default(),
            idle_end: Arc::default(),
        }
    }

    /// What to do when a conversation's process ends because nobody wrote in it.
    pub(crate) fn when_idle(&self, then: IdleEnd) {
        *lock(&self.idle_end) = Some(then);
    }

    /// The conversations whose process is there, as work and conversation.
    pub(crate) fn live(&self) -> Vec<(String, String)> {
        lock(&self.registry)
            .open
            .iter()
            .filter(|(_, session)| !session.thread.is_finished())
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Whether a live process is there that has seen everything up to `after`.
    fn reusable(&self, key: &Name, after: Option<&str>, layer: u64) -> bool {
        lock(&self.registry).open.get(key).is_some_and(|session| {
            lock(&session.shared.covered)
                .as_ref()
                .is_some_and(|(covered, held)| Some(covered.as_str()) == after && *held == layer)
        })
    }

    fn submit(&self, key: &Name, job: Box<Job>) -> bool {
        let mut registry = lock(&self.registry);
        if self.quit.is_cancelled() {
            return false;
        }
        let mut command = Command::Turn(job);
        if let Some(session) = registry.open.get(key) {
            match session.commands.send(command) {
                Ok(()) => return true,
                Err(error) => command = error.0,
            }
        }
        let Command::Turn(job) = command else {
            return false;
        };
        let Some(session) = self.start(key, job) else {
            return false;
        };
        if let Some(old) = registry.open.insert(key.clone(), session) {
            registry.retired.push(old.thread);
        }
        registry.retired.retain(|thread| !thread.is_finished());
        true
    }

    fn start(&self, key: &Name, job: Box<Job>) -> Option<Session> {
        let (commands, inbox) = unbounded_channel();
        let shared = Arc::<Shared>::default();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .ok()?;
        let (idle, quit, observed) = (self.idle, self.quit.clone(), shared.clone());
        let idle_end = self.idle_end.clone();
        let (work_id, conversation) = key.clone();
        let thread = std::thread::Builder::new()
            .name("vivarium-chat-live".to_owned())
            .spawn(move || {
                let quiet =
                    runtime.block_on(claude::live::session::serve(inbox, idle, quit, observed));
                let then = lock(&idle_end).clone();
                if let Some(then) = then.filter(|_| quiet) {
                    then(&work_id, &conversation);
                }
            })
            .ok()?;
        commands.send(Command::Turn(job)).ok()?;
        Some(Session {
            commands,
            shared,
            thread,
        })
    }

    /// Ends the process of a conversation that was closed. It goes once the reply it is giving, if any, ends.
    pub(crate) fn close(&self, work: &str, conversation: &str) {
        let closed = key(work, conversation);
        self.close_where(|name| *name == closed);
    }

    /// Ends every process that is not of this work: the author moved to another one.
    pub(crate) fn close_other_than(&self, work: &str) {
        self.close_where(|(of, _)| of != work);
    }

    pub(crate) fn close_all(&self) {
        self.close_where(|_| true);
    }

    fn close_where(&self, closing: impl Fn(&Name) -> bool) {
        let mut registry = lock(&self.registry);
        let names: Vec<_> = registry
            .open
            .keys()
            .filter(|name| closing(name))
            .cloned()
            .collect();
        for name in names {
            if let Some(session) = registry.open.remove(&name) {
                let _ = session.commands.send(Command::Close);
                registry.retired.push(session.thread);
            }
        }
    }

    /// The app is quitting: every process ends, mid-reply too, and its thread is joined.
    pub(crate) fn shutdown(&self) {
        self.quit.cancel();
        self.close_all();
        let threads = std::mem::take(&mut lock(&self.registry).retired);
        for thread in threads {
            let _ = thread.join();
        }
    }
}

impl Claude {
    /// Answers a conversation's reply with its live process, starting or replacing it as needed. `None` when
    /// no live process could answer: the reply is then asked the turn-by-turn way.
    pub(crate) async fn chat_live(
        &self,
        turn: &Turn,
        (follows, reply): (&Follows, &Reply<'_>),
        mut report: impl FnMut(ChatOutput<'_>),
    ) -> Option<ChatStage> {
        let stop = &reply.scope.stop;
        let name = key(&follows.work, &follows.conversation);
        let launch = self.launch(stop).await.ok()?;
        let layer = fingerprint(reply.server, turn.system.as_deref(), &turn.tuning);
        if !self
            .sessions
            .reusable(&name, follows.after.as_deref(), layer)
            && let Some(stage) = unready(self.status(stop).await)
        {
            return Some(stage);
        }
        let (events, inbox) = unbounded_channel();
        let job = Job {
            launch,
            server: reply.server.clone(),
            layer,
            scope: reply.scope.clone(),
            turn: turn.clone(),
            follows: follows.clone(),
            stop: stop.clone(),
            events,
        };
        self.sessions.reply(&name, job, inbox, &mut report).await
    }
}

impl Sessions {
    /// Sends the reply to the conversation's process and reports what it says until it ends.
    async fn reply(
        &self,
        name: &Name,
        job: Job,
        mut inbox: UnboundedReceiver<Event>,
        report: &mut impl FnMut(ChatOutput<'_>),
    ) -> Option<ChatStage> {
        let stop = job.stop.clone();
        if !self.submit(name, Box::new(job)) {
            return None;
        }
        loop {
            tokio::select! {
                biased;
                () = stop.cancelled() => return Some(ChatStage::Stopped),
                event = inbox.recv() => match event? {
                    Event::Output(output) => report(output.lend()),
                    Event::End(stage) => return stage,
                },
            }
        }
    }
}
