//! One turn with the copy: what is new comes and is joined, then what this device has goes. A refused push is never forced: what the
//! copy holds is brought first.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::changes::mark_of;
use super::icloud;
use crate::base::locks::lock;
use crate::base::trouble_log::{Heeded, Level, Line, note};
use crate::cloud;
use crate::cloud::payload::{CloudOutcome, CloudProgress, CloudRefusal, CloudState};
use crate::engine::Engine;
use crate::library::space;
use crate::store::remote::RemoteError;
use crate::store::{self, Git, device};

/// How many versions of the first upload go at a time, so that one that is cut goes on from the last that arrived.
const AT_ONCE: usize = 50;

/// What the last turn came to, and when.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Last {
    pub(super) state: Turn,
    at: Option<Instant>,
}

/// How a turn ended.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Turn {
    #[default]
    Done,
    /// With how many of how many files have gone, when it says.
    Running(Option<(u32, u32)>),
    /// Something of hers is in the way for a moment: she is typing, or git is busy.
    Later,
    Offline,
    Failed,
    SignIn,
    Gone,
    NoRoom,
    InICloud,
}

impl Turn {
    pub(super) fn shown(self, pending: u32) -> CloudState {
        match self {
            Turn::Done if pending == 0 => CloudState::UpToDate,
            Turn::Done | Turn::Offline => CloudState::Waiting,
            Turn::Running(counted) => CloudState::CatchingUp {
                progress: counted.map(|(done, total)| CloudProgress {
                    done,
                    total,
                    ..CloudProgress::default()
                }),
                incoming: None,
            },
            Turn::Later => CloudState::CatchingUp {
                progress: None,
                incoming: None,
            },
            Turn::Failed => CloudState::Failed,
            Turn::SignIn => CloudState::SignIn,
            Turn::Gone => CloudState::Gone,
            Turn::NoRoom => CloudState::NoRoom,
            Turn::InICloud => CloudState::InICloud,
        }
    }
}

impl Last {
    /// Whether nothing has been tried yet.
    pub(super) fn first(self) -> bool {
        self.at.is_none()
    }

    /// Whether it is time to try again by itself, without her.
    pub(super) fn retries(self) -> bool {
        let wait = match self.state {
            Turn::Later => Duration::from_secs(5),
            Turn::Offline => Duration::from_secs(30),
            Turn::Failed | Turn::NoRoom => Duration::from_secs(3 * 60),
            _ => return false,
        };
        self.at.is_none_or(|at| at.elapsed() >= wait)
    }
}

impl From<RemoteError> for Turn {
    fn from(error: RemoteError) -> Self {
        match error {
            RemoteError::Offline => Turn::Offline,
            RemoteError::SignIn => Turn::SignIn,
            RemoteError::Gone => Turn::Gone,
            RemoteError::NoRoom => Turn::NoRoom,
            RemoteError::Behind | RemoteError::Failed => Turn::Failed,
        }
    }
}

/// A turn with the copy that waits or fails, with why.
fn note_turn(state: Turn) {
    let level = match state {
        Turn::Done | Turn::Running(_) => return,
        Turn::Later | Turn::Offline => Level::Warn,
        _ => Level::Error,
    };
    let line = Line::new("cloud", "turn").code(&format!("{state:?}"));
    note(level, line);
}

/// What a turn works with.
pub(super) struct Turning<'a> {
    pub(super) root: &'a Path,
    pub(super) copy: crate::store::remote::Copy,
    pub(super) settings: cloud::Settings,
}

impl Turning<'_> {
    fn git(&self) -> Git {
        store::cloud_git(self.root)
    }

    fn push(&self, what: &str) -> Result<(), RemoteError> {
        let args = ["push", "--quiet", &self.copy.address, what];
        self.git().talk(&self.copy, &args, None).map(drop)
    }

    fn push_watched(
        &self,
        what: &str,
        watch: &mut dyn FnMut(u32) -> bool,
    ) -> Result<(), RemoteError> {
        let args = ["push", "--progress", &self.copy.address, what];
        self.git().talk_watched(&self.copy, &args, watch)
    }

    /// The copy's branch, which must still be there once it was.
    pub(super) fn find(&self) -> Result<Option<String>, Turn> {
        let found = cloud::heads(&self.git(), &self.copy)?;
        let was = cloud::commit_at(&self.git(), cloud::TRACKED).is_some();
        match found.main {
            None if was => Err(Turn::Gone),
            main => Ok(main),
        }
    }

    pub(super) fn fetch(&self) -> Result<(), Turn> {
        let branch = format!("+{}:{}", cloud::BRANCH, cloud::TRACKED);
        let devices = "+refs/vivarium/devices/*:refs/vivarium/devices/*";
        let args = [
            "fetch",
            "--quiet",
            "--no-tags",
            &self.copy.address,
            &branch,
            devices,
        ];
        self.git().talk(&self.copy, &args, None)?;
        Ok(())
    }

    /// The versions to send one after another, the last one being all of it.
    fn steps(&self, image: &str) -> Vec<String> {
        let not = cloud::commit_at(&self.git(), cloud::TRACKED).map(|have| format!("^{have}"));
        let mut args = vec!["rev-list", "--first-parent", "--reverse", image];
        args.extend(not.as_deref());
        let told = self.git().read(&args, &[]).unwrap_or_default();
        let commits: Vec<String> = String::from_utf8_lossy(&told)
            .lines()
            .map(str::to_owned)
            .collect();
        let last = commits.len().saturating_sub(1);
        commits
            .into_iter()
            .enumerate()
            .filter(|(at, _)| *at == last || (at + 1) % AT_ONCE == 0)
            .map(|(_, commit)| commit)
            .collect()
    }

    /// Notes that this device caught up, and tells the copy. A note that does not arrive is told the next time.
    fn stamp(&mut self) {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).ok();
        self.settings.caught_up_at = now.and_then(|now| u32::try_from(now.as_secs()).ok());
        let settings = &self.settings;
        if let Some(reference) =
            cloud::stamp(&self.git(), &settings.device_id, &settings.device_name)
        {
            self.push(&format!("{reference}:{reference}"))
                .noted("cloud", "stamp-not-sent");
        }
    }
}

impl Engine {
    /// «Poner al día», and what the app does when it opens or comes back: saves a version, brings what is new and uploads.
    pub(crate) fn cloud_catch_up(&self) {
        // A download that was cut goes on instead: there is nothing to catch up with until it ends.
        if let Ok(root) = self.root()
            && self.go_on_bringing(&root, true)
        {
            return;
        }
        self.cloud_turn(true);
    }

    /// Uploads the versions the copy has not taken, bringing first only when the copy holds something this device has not seen.
    pub(crate) fn cloud_upload(&self) {
        self.cloud_turn(false);
    }

    fn cloud_turn(&self, bring: bool) {
        let _one = lock(&self.cloud.one);
        let Ok(root) = self.root() else { return };
        // A folder half filled would read as one with everything else deleted.
        if device::half_filled(&root) {
            return;
        }
        // Nothing is recorded, uploaded or brought for a folder that is not the space any more.
        if self.was_noted(&root) && !cloud::is_space(&root) {
            return self.turn_is(Some(&root), Turn::Failed);
        }
        let Some(settings) = self.connected(&root) else {
            return;
        };
        self.turn_is(Some(&root), Turn::Running(None));
        let came_to = if icloud::holds(&root) {
            Err(Turn::InICloud)
        } else {
            self.turn_with(&root, settings, bring)
        };
        self.turn_is(Some(&root), came_to.err().unwrap_or_default());
    }

    fn turn_with(&self, root: &Path, settings: cloud::Settings, bring: bool) -> Result<(), Turn> {
        let user = settings.user.clone();
        let copy = self.copy_of(&settings.address, user.as_deref(), settings.github)?;
        let mut turning = Turning {
            root,
            copy,
            settings,
        };
        self.finish_landing(root)?;
        let mut came_to = self.exchange(&mut turning, bring);
        // A token GitHub refused is renewed once, and the turn taken again.
        if came_to == Err(Turn::SignIn)
            && let Some(copy) = self.renewed(&turning.copy)
        {
            turning.copy = copy?;
            came_to = self.exchange(&mut turning, bring);
        }
        if came_to.is_ok() {
            turning.stamp();
        }
        cloud::save(root, &turning.settings).noted("cloud", "settings-not-saved");
        came_to
    }

    /// How a download that went on by itself ended, for when to try again and what the screens show.
    pub(super) fn download_came_to(&self, root: &Path, outcome: &CloudOutcome) {
        let turn = match outcome {
            CloudOutcome::Refused {
                why: CloudRefusal::SignIn,
            } => Turn::SignIn,
            CloudOutcome::Refused { .. } => Turn::Offline,
            _ => Turn::Done,
        };
        self.turn_is(Some(root), turn);
    }

    /// Notes how a turn is going. `of` is the space it is about, told when it starts and ends; in between it goes without.
    pub(super) fn turn_is(&self, of: Option<&Path>, state: Turn) {
        note_turn(state);
        let root = of.map(Path::to_path_buf).or_else(|| self.root().ok());
        {
            let mut inner = lock(&self.cloud.inner);
            if let Some(of) = of {
                inner.last_of = Some(of.to_path_buf());
            }
            if !matches!(state, Turn::Running(_)) {
                inner.incoming = None;
                inner.sending = None;
                inner.answered = root;
            }
            inner.last = Last {
                state,
                at: Some(Instant::now()),
            };
        }
        self.cloud_changed();
    }

    fn exchange(&self, turning: &mut Turning<'_>, bring: bool) -> Result<(), Turn> {
        if bring {
            self.record_for_the_copy(turning.root).ok_or(Turn::Later)?;
            super::land::during("record");
            self.take_from_copy(turning)?;
        }
        match self.send(turning) {
            Err(Sent::Behind) if !bring => self.exchange(turning, true),
            Err(Sent::Behind) => Err(Turn::Later),
            Err(Sent::Not(turn)) => Err(turn),
            Ok(()) => Ok(()),
        }
    }

    fn send(&self, turning: &mut Turning<'_>) -> Result<(), Sent> {
        turning.find().map_err(Sent::Not)?;
        let failed = Sent::Not(Turn::Failed);
        let head = cloud::commit_at(&turning.git(), "HEAD").ok_or(failed)?;
        let image = cloud::image(turning.root, &head).ok_or(failed)?;
        let git = turning.git();
        let tracked = cloud::commit_at(&git, cloud::TRACKED);
        if !tracked.is_some_and(|have| cloud::holds_commit(&git, &have, &image)) {
            super::land::during("send");
            self.send_in_steps(turning, &image)?;
        }
        turning.settings.pushed = Some(head);
        Ok(())
    }

    /// Sends it a part after another. «Desconectar» ends it there: what is up by then stays up.
    fn send_in_steps(&self, turning: &Turning<'_>, image: &str) -> Result<(), Sent> {
        let first = turning.settings.pushed.is_none();
        let steps = turning.steps(image);
        let mut upload = Upload::new(turning, image, first, steps.len());
        for (done, commit) in (0..).zip(&steps) {
            super::land::during("step");
            if self.is_leaving() {
                return Err(Sent::Not(Turn::Later));
            }
            self.upload_is(&mut upload, done, 0);
            let what = format!("{commit}:{}", cloud::BRANCH);
            let mut watch = |percent| {
                self.upload_is(&mut upload, done, percent);
                !self.is_leaving()
            };
            let pushed = turning.push_watched(&what, &mut watch);
            pushed.map_err(|error| match error {
                _ if self.is_leaving() => Sent::Not(Turn::Later),
                RemoteError::Behind => Sent::Behind,
                error => Sent::Not(error.into()),
            })?;
            cloud::point(&turning.git(), cloud::TRACKED, commit).ok_or(Sent::Not(Turn::Failed))?;
        }
        Ok(())
    }

    /// Says how far an upload is, when that is news.
    fn upload_is(&self, upload: &mut Upload, step: u32, percent: u32) {
        if let Some((done, total)) = upload.news(step, percent) {
            lock(&self.cloud.inner).sending = upload.tree(done).map(str::to_owned);
            self.turn_is(None, Turn::Running(Some((done, total))));
        }
    }
}

/// How far the first upload is, in files, as she counts her work. The later ones say nothing.
#[derive(Default)]
struct Upload {
    files: Option<u32>,
    /// The title of each tree, by the place of its first file.
    trees: Vec<(u32, String)>,
    steps: u32,
    said: Option<u32>,
}

impl Upload {
    fn new(turning: &Turning<'_>, image: &str, first: bool, steps: usize) -> Self {
        let steps = number(steps);
        if !first {
            return Upload {
                steps,
                ..Upload::default()
            };
        }
        let git = turning.git();
        let args = ["ls-tree", "-r", "-z", "--name-only", image];
        let told = git.read(&args, &[]).unwrap_or_default();
        let told = String::from_utf8_lossy(&told);
        let files: Vec<&str> = told.split_terminator('\0').collect();
        Upload {
            files: Some(number(files.len())),
            trees: trees_of(&git, image, &files),
            steps,
            said: None,
        }
    }

    /// How many of how many files have gone, when that is news.
    fn news(&mut self, step: u32, percent: u32) -> Option<(u32, u32)> {
        let total = self.files?;
        // Git counts what it writes, not files: the files are told in the same proportion.
        let done = u64::from(total) * u64::from(step * 100 + percent.min(100))
            / u64::from(self.steps.max(1) * 100);
        let done = u32::try_from(done).unwrap_or(total);
        (self.said.replace(done) != Some(done)).then_some((done, total))
    }

    /// The tree whose files go once `done` of them have gone.
    fn tree(&self, done: u32) -> Option<&str> {
        let begun = self.trees.iter().rev().find(|(first, _)| *first <= done);
        begun.map(|(_, title)| title.as_str())
    }
}

/// The trees of a version by their title, each with the place of its first file among all of them.
fn trees_of(git: &store::Git, image: &str, files: &[&str]) -> Vec<(u32, String)> {
    let mut first: BTreeMap<String, u32> = BTreeMap::new();
    for (at, mark) in (0..).zip(files.iter().map(|path| mark_of(path))) {
        if let Some(mark) = mark {
            first.entry(mark).or_insert(at);
        }
    }
    let marks: Vec<String> = first.keys().cloned().collect();
    let ids = cloud::ids_at(git, image, &marks);
    let texts = cloud::readable(git, ids.values().cloned().collect());
    let title = |mark: &str| space::tree_title(texts.get(ids.get(mark)?)?);
    let mut trees: Vec<(u32, String)> = first
        .iter()
        .filter_map(|(mark, at)| Some((*at, title(mark)?)))
        .collect();
    trees.sort();
    trees
}

fn number(of: usize) -> u32 {
    u32::try_from(of).unwrap_or(u32::MAX)
}

/// Why what this device has did not go.
#[derive(Clone, Copy)]
enum Sent {
    /// The copy holds something newer.
    Behind,
    Not(Turn),
}
