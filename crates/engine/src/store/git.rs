//! The one way Vivarium runs git: in the author space's own repository, and never anywhere else.
//!
//! Git is told which repository and which work tree to use and where to stop looking for one, so it never
//! walks up into a repository that encloses the space. It is never asked to fetch. The author's hooks,
//! filters, file system monitor and commit signing are left out of what Vivarium does, and nothing git
//! prints is shown to the author.

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::base::reads;
use crate::base::trouble_log::{Heeded, Level, Line, git_kind, note};

/// More loose objects than these in one folder of the 256 are too many: about a thousand in all.
const MANY_LOOSE: usize = 4;

/// Whether libgit2 is in this build.
pub(super) const PHONE_GIT: bool = cfg!(any(feature = "phone-git", test));

#[cfg(any(feature = "phone-git", test))]
use super::phone_git as phone;

/// Without libgit2 a phone's space keeps no git, so none of this is reached.
#[cfg(not(any(feature = "phone-git", test)))]
mod phone {
    use std::io;
    use std::path::Path;

    use super::Writing;

    pub(super) fn init(_: &Path) -> io::Result<()> {
        Err(io::Error::other("this build has no git for the phone"))
    }

    pub(super) fn blobs(_: &Path, _: Vec<String>) -> Vec<(String, Vec<u8>)> {
        Vec::new()
    }

    pub(super) fn missing_ref(_: &Path, _: &str) -> bool {
        false
    }

    pub(super) fn run(_: &Path, _: &[&str], _: &[&str], _: Writing<'_>) -> Option<Vec<u8>> {
        None
    }

    pub(super) fn advance(
        _: &Path,
        _: &str,
        _: (&str, &str),
        _: impl FnOnce() -> bool,
    ) -> Option<()> {
        None
    }
}

/// Variables that would send git to another repository, another index or another object store, or make
/// it read the paths it is given from somewhere else.
const REDIRECTING: [&str; 8] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_NAMESPACE",
    "GIT_PREFIX",
];

/// Who a version is recorded under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Identity {
    pub(crate) name: String,
    pub(crate) email: String,
}

/// What a git command that writes needs besides its arguments.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Writing<'a> {
    /// The bytes fed to it.
    pub(crate) input: Option<&'a [u8]>,
    /// The index it works on: Vivarium's own, never the author's.
    pub(crate) index: Option<&'a Path>,
    /// Who the version is recorded under.
    pub(crate) identity: Option<&'a Identity>,
    pub(crate) date: Option<&'a str>,
}

/// Git, pointed at one author space.
pub(crate) struct Git {
    root: PathBuf,
    local: io::Result<bool>,
    /// Whether libgit2 answers for this space, and no process is started.
    phone: bool,
}

impl Git {
    pub(crate) fn new(root: &Path) -> Self {
        let phone = cfg!(target_os = "ios") || super::side::on_phone(root);
        Git {
            root: root.to_path_buf(),
            // An iOS app cannot start a process: without libgit2 in the build, git keeps nothing there.
            local: if phone && !PHONE_GIT {
                Ok(false)
            } else {
                local_repository(&root.join(".git"))
            },
            phone,
        }
    }

    pub(crate) fn init(&self) -> io::Result<()> {
        if self.phone {
            return phone::init(&self.root);
        }
        let mut command = self.command(
            &[
                "init",
                "--quiet",
                "--template=",
                "--initial-branch=main",
                "--ref-format=files",
            ],
            &[],
            Writing::default(),
        );
        command
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("GIT_CONFIG_PARAMETERS")
            .env_remove("GIT_CONFIG_COUNT");
        output(&mut command, None)
            .ok_or_else(|| io::Error::other("git could not start versions"))?;
        Ok(())
    }

    /// The Markdown files of the newest version, each with the id of what it holds. None when git did not answer.
    pub(super) fn versioned_markdown(&self) -> Option<Vec<(PathBuf, String)>> {
        let listing = self.read(&["ls-tree", "-r", "-z", "--full-tree", "HEAD"], &[])?;
        Some(
            listing
                .split(|byte| *byte == 0)
                .filter_map(blob_entry)
                .collect(),
        )
    }

    /// The Markdown files of `folder` that are new to git and that nothing has it ignore.
    pub(super) fn new_markdown(&self, folder: &str) -> Vec<PathBuf> {
        let args = ["ls-files", "--others", "--exclude-standard", "-z"];
        let listing = self.read(&args, &[folder]).unwrap_or_default();
        listing
            .split(|byte| *byte == 0)
            .filter_map(|path| Some(PathBuf::from(std::str::from_utf8(path).ok()?)))
            .filter(|path| super::library::is_markdown(path))
            .collect()
    }

    /// What the blobs with these ids say, asked of git all at once. One it does not hold is left out.
    /// Only ids are asked: a name such as `HEAD:path`, which may come from a file somebody else wrote, names nothing here.
    pub(crate) fn blobs(&self, ids: Vec<String>) -> Vec<(String, Vec<u8>)> {
        self.answered_blobs(ids).unwrap_or_default()
    }

    /// The same, telling apart that git did not answer: none then, and not that it holds none of them.
    pub(super) fn answered_blobs(&self, mut ids: Vec<String>) -> Option<Vec<(String, Vec<u8>)>> {
        ids.retain(|id| is_object_id(id));
        if ids.is_empty() {
            return Some(Vec::new());
        }
        if !self.keeps() {
            return None;
        }
        if self.phone {
            return Some(phone::blobs(&self.root, ids));
        }
        Some(blobs_told(&self.batch("--batch", &ids)?))
    }

    /// The contents of the blobs with these ids, but only of those no bigger than `limit`. Only ids are asked, never names, so that
    /// no file name can be taken for two questions; if git does not answer each one, nothing is given.
    pub(crate) fn small_blobs(&self, ids: Vec<String>, limit: usize) -> Vec<(String, Vec<u8>)> {
        if ids.is_empty() || !self.keeps() || !ids.iter().all(|id| is_object_id(id)) {
            return Vec::new();
        }
        // libgit2 has what it read already: the sizes are those of what it hands over.
        if self.phone {
            let mut told = phone::blobs(&self.root, ids);
            told.retain(|(_, content)| content.len() <= limit);
            return told;
        }
        let sizes = self.batch("--batch-check", &ids).unwrap_or_default();
        let sizes = String::from_utf8_lossy(&sizes);
        if sizes.lines().count() != ids.len() {
            return Vec::new();
        }
        let small = sizes
            .lines()
            .filter_map(header)
            .filter(|(_, kind, size)| *kind == "blob" && *size <= limit)
            .map(|(id, _, _)| id.to_owned())
            .collect();
        self.blobs(small)
    }

    /// What `cat-file` answers when asked all these at once.
    fn batch(&self, mode: &str, names: &[String]) -> Option<Vec<u8>> {
        let mut command = self.command(&["cat-file", mode], &[], Writing::default());
        command.env("GIT_OPTIONAL_LOCKS", "0").stdin(Stdio::piped());
        let mut child = command.spawn().ok()?;
        let mut asks = child.stdin.take()?;
        let asked = names.join("\n") + "\n";
        // Git answers while it is asked: with both ends in one thread each could wait for the other.
        let told = std::thread::scope(|scope| {
            scope.spawn(move || asks.write_all(asked.as_bytes()));
            child.wait_with_output()
        });
        told.ok()
            .filter(|told| told.status.success())
            .map(|told| told.stdout)
    }

    /// Whether this is a phone's space, where libgit2 answers.
    #[cfg(any(feature = "phone-git", test))]
    pub(crate) fn on_phone(&self) -> bool {
        self.phone
    }

    /// Whether the space keeps versions: there is a repository at its root.
    pub(crate) fn keeps(&self) -> bool {
        matches!(self.local, Ok(true))
    }

    /// An I/O error prevented checking whether the repository is local.
    pub(crate) fn unavailable(&self) -> bool {
        self.local.is_err()
    }

    /// Whether no operation of the author's is half done: a merge, a squash merge waiting for its
    /// commit, a cherry-pick, a revert, a rebase or a bisect.
    pub(crate) fn idle(&self) -> bool {
        [
            "MERGE_HEAD",
            "SQUASH_MSG",
            "CHERRY_PICK_HEAD",
            "REVERT_HEAD",
            "rebase-merge",
            "rebase-apply",
            "BISECT_LOG",
            "sequencer",
        ]
        .iter()
        .all(|path| absent(&self.dir().join(path)))
    }

    /// Packs the loose objects of the space once there are many: every look at the repository walks each file under `.git`,
    /// and nothing else packs them, since Vivarium's versions start no maintenance of git's. Nothing is dropped: what no
    /// version reaches is packed too. libgit2 does not do it on a phone.
    pub(super) fn pack_loose(&self) {
        if self.phone || !self.keeps() {
            return;
        }
        // Git's own estimate: the ids are spread evenly, so one folder of the 256 says how many there are.
        let sample = fs::read_dir(self.dir().join("objects/17")).map_or(0, Iterator::count);
        if sample > MANY_LOOSE {
            let args = ["repack", "-d", "-q", "--geometric=2"];
            self.write(&args, &[], Writing::default());
        }
    }

    /// The space's folder.
    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn dir(&self) -> PathBuf {
        self.root.join(".git")
    }

    pub(crate) fn missing_ref(&self, reference: &str) -> bool {
        if !self.keeps() {
            return false;
        }
        if self.phone {
            return phone::missing_ref(&self.root, reference);
        }
        self.command(
            &["show-ref", "--exists", reference],
            &[],
            Writing::default(),
        )
        .status()
        .is_ok_and(|status| status.code() == Some(2))
    }

    /// Asks git something that leaves the repository as it was, about `paths` inside the space. None when
    /// git refused.
    pub(crate) fn read(&self, args: &[&str], paths: &[&str]) -> Option<Vec<u8>> {
        if !self.keeps() {
            return None;
        }
        if self.phone {
            return phone::run(&self.root, args, paths, Writing::default());
        }
        let mut command = self.command(args, paths, Writing::default());
        command.env("GIT_OPTIONAL_LOCKS", "0");
        output(&mut command, None)
    }

    /// Checks the effective ignore rules and rejects paths already tracked in the index.
    pub(super) fn ignores(&self, paths: &[&str]) -> bool {
        let input = paths.join("\0") + "\0";
        let args = ["check-ignore", "-z", "--stdin"];
        let told = if self.phone {
            let writing = Writing {
                input: Some(input.as_bytes()),
                ..Writing::default()
            };
            phone::run(&self.root, &args, &[], writing)
        } else {
            let mut command = self.command(&args, &[], Writing::default());
            output(&mut command, Some(input.as_bytes()))
        };
        told.as_deref() == Some(input.as_bytes())
    }

    /// Asks git to write something. None when git refused: nothing of Vivarium's was lost.
    pub(crate) fn write(
        &self,
        args: &[&str],
        paths: &[&str],
        writing: Writing<'_>,
    ) -> Option<Vec<u8>> {
        if !self.keeps() {
            return None;
        }
        if self.phone {
            return phone::run(&self.root, args, paths, writing);
        }
        let mut command = self.command(args, paths, writing);
        output(&mut command, writing.input)
    }

    /// Locks the destination before confirming the checked-out ref still matches. An OID match
    /// alone can replace a symbolic HEAD with a detached one if both point at the same commit.
    pub(crate) fn advance(
        &self,
        reference: &str,
        new: &str,
        old: &str,
        ready: impl FnOnce() -> bool,
    ) -> Option<()> {
        if !matches!(local_repository(&self.dir()), Ok(true)) {
            return None;
        }
        if self.phone {
            return phone::advance(&self.root, reference, (new, old), ready);
        }
        let mut child = self
            .command(&["update-ref", "--stdin", "-z"], &[], Writing::default())
            .stdin(Stdio::piped())
            .spawn()
            .ok()?;
        let committed = (|| {
            let mut input = child.stdin.take()?;
            let mut output = BufReader::new(child.stdout.take()?);
            prepare_ref(&mut input, &mut output, reference, new, old)?;
            ready().then_some(())?;
            input.write_all(b"commit\0").ok()?;
            confirmed(&mut output, "commit: ok\n")
        })();
        let status = child.wait().ok()?;
        committed.filter(|()| status.success())
    }

    pub(crate) fn command(&self, args: &[&str], paths: &[&str], writing: Writing<'_>) -> Command {
        #[cfg(test)]
        stall::wait(&self.root, args);
        reads::note_process();
        let mut command = Command::new("git");
        restrict_environment(&mut command);
        // A question about patterns says so with its own magic.
        let patterns = args.iter().any(|arg| arg.starts_with(":(glob)"));
        if args.first() != Some(&"check-ignore") && !patterns {
            command.arg("--literal-pathspecs");
        }
        command
            .arg("--no-pager")
            .args([
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "core.fsmonitor=false",
                "-c",
                "splitIndex.sharedIndexExpire=never",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args);
        if !paths.is_empty() {
            command.arg("--").args(paths);
        }
        command
            .current_dir(&self.root)
            .env("GIT_DIR", self.dir())
            .env("GIT_WORK_TREE", &self.root)
            .env("GIT_CEILING_DIRECTORIES", self.ceiling())
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_NO_LAZY_FETCH", "1")
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .env("GIT_TRACE2", "0")
            .env("GIT_TRACE2_EVENT", "0")
            .env("GIT_TRACE2_PERF", "0")
            .env("GIT_ALLOW_PROTOCOL", "")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if let Some(index) = writing.index {
            command.env("GIT_INDEX_FILE", index);
        }
        configure_commit(&mut command, writing);
        command
    }

    /// The folder above the space: git is told not to look for a repository in it or above it.
    fn ceiling(&self) -> PathBuf {
        self.root
            .parent()
            .map_or_else(|| self.root.clone(), Path::to_path_buf)
    }
}

/// In a test: git on one space does not answer a command until it is let go, as with a long history or a slow disk.
#[cfg(test)]
pub(crate) mod stall {
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Condvar, Mutex, PoisonError};
    use std::time::Duration;

    use crate::base::locks::lock;

    /// The longest anything waits: a test that fails must not hang the run.
    const MOST: Duration = Duration::from_secs(30);

    struct Gate {
        /// Whether somebody waits on git, and whether git answers again.
        at: Mutex<(bool, bool)>,
        turned: Condvar,
        /// The command that waits.
        verb: &'static str,
    }

    static STALLED: Mutex<BTreeMap<PathBuf, Arc<Gate>>> = Mutex::new(BTreeMap::new());

    pub(crate) struct Stall {
        root: PathBuf,
        gate: Arc<Gate>,
    }

    impl Stall {
        /// Holds still the next `git <verb>` of the space, and every one after it.
        pub(crate) fn of(root: &Path, verb: &'static str) -> Stall {
            let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
            let gate = Arc::new(Gate {
                at: Mutex::default(),
                turned: Condvar::new(),
                verb,
            });
            lock(&STALLED).insert(root.clone(), Arc::clone(&gate));
            Stall { root, gate }
        }

        /// Whether somebody is waiting on git, once somebody does or it has been too long.
        pub(crate) fn reached(&self) -> bool {
            let at = lock(&self.gate.at);
            let waited = self.gate.turned.wait_timeout_while(at, MOST, |at| !at.0);
            waited.unwrap_or_else(PoisonError::into_inner).0.0
        }
    }

    impl Drop for Stall {
        fn drop(&mut self) {
            lock(&STALLED).remove(&self.root);
            lock(&self.gate.at).1 = true;
            self.gate.turned.notify_all();
        }
    }

    pub(super) fn wait(root: &Path, args: &[&str]) {
        if lock(&STALLED).is_empty() {
            return;
        }
        let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        let gate = lock(&STALLED).get(&root).cloned();
        let Some(gate) = gate.filter(|gate| args.contains(&gate.verb)) else {
            return;
        };
        let mut at = lock(&gate.at);
        at.0 = true;
        gate.turned.notify_all();
        let waited = gate.turned.wait_timeout_while(at, MOST, |at| !at.1);
        drop(waited.unwrap_or_else(PoisonError::into_inner));
    }
}

#[cfg(test)]
thread_local! {
    /// How many seconds ahead of the real one the clock of the device a test is driving runs.
    pub(crate) static SKEW: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
fn skewed(command: &mut Command) {
    let skew = SKEW.get();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let Ok(now) = now else { return };
    if skew != 0 {
        let date = format!("@{} +0000", now.as_secs().saturating_add_signed(skew));
        command
            .env("GIT_AUTHOR_DATE", &date)
            .env("GIT_COMMITTER_DATE", &date);
    }
}

fn configure_commit(command: &mut Command, writing: Writing<'_>) {
    #[cfg(test)]
    skewed(command);
    if let Some(identity) = writing.identity {
        command
            .env("GIT_AUTHOR_NAME", &identity.name)
            .env("GIT_AUTHOR_EMAIL", &identity.email)
            .env("GIT_COMMITTER_NAME", &identity.name)
            .env("GIT_COMMITTER_EMAIL", &identity.email);
    }
    if let Some(date) = writing.date {
        command
            .env("GIT_AUTHOR_DATE", date)
            .env("GIT_COMMITTER_DATE", date);
    }
}

/// The version HEAD points at, read from the repository's own files without starting git. None when they do not say it in a
/// way that is read here, as with another ref format.
pub(super) fn head_at(root: &Path) -> Option<String> {
    let dir = root.join(".git");
    let head = fs::read_to_string(dir.join("HEAD")).ok()?;
    let id = match head.trim().strip_prefix("ref: ") {
        None => head,
        Some(name) if name.starts_with("refs/") => match fs::read_to_string(dir.join(name)) {
            Ok(id) => id,
            Err(error) if error.kind() == io::ErrorKind::NotFound => packed(&dir, name)?,
            Err(_) => return None,
        },
        Some(_) => return None,
    };
    is_object_id(id.trim()).then(|| id.trim().to_owned())
}

/// Where a ref that has no file of its own points, as `packed-refs` lists it.
fn packed(dir: &Path, name: &str) -> Option<String> {
    let listing = fs::read_to_string(dir.join("packed-refs")).ok()?;
    let line = listing
        .lines()
        .filter_map(|line| line.split_once(' '))
        .find(|(_, listed)| *listed == name)?;
    Some(line.0.to_owned())
}

/// Whether it is the id of an object, whole.
pub(crate) fn is_object_id(id: &str) -> bool {
    matches!(id.len(), 40 | 64) && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// A header of `cat-file`: exactly an id, a known kind and a size. Anything else, «<name> missing» among it, is none.
fn header(line: &str) -> Option<(&str, &str, usize)> {
    let mut words = line.split(' ');
    let (id, kind, size) = (words.next()?, words.next()?, words.next()?);
    let known = matches!(kind, "blob" | "tree" | "commit" | "tag");
    let whole = words.next().is_none() && is_object_id(id) && known;
    whole.then(|| Some((id, kind, size.parse().ok()?)))?
}

/// The blobs in what `git cat-file --batch` answers: a line with the id, the type and the size of each, what it says and an end of line.
fn blobs_told(mut told: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut blobs = Vec::new();
    while let Some(end) = told.iter().position(|byte| *byte == b'\n') {
        let line = String::from_utf8_lossy(&told[..end]);
        told = &told[end + 1..];
        // One it does not hold is told as missing, and nothing follows.
        let Some((id, kind, size)) = header(&line) else {
            continue;
        };
        let Some(says) = told.get(..size) else { break };
        if kind == "blob" {
            blobs.push((id.to_owned(), says.to_vec()));
        }
        told = told.get(size + 1..).unwrap_or_default();
    }
    blobs
}

pub(super) fn blob_entry(line: &[u8]) -> Option<(PathBuf, String)> {
    let (meta, path) = std::str::from_utf8(line).ok()?.split_once('\t')?;
    let (kind, oid) = meta.split_once(" blob ")?;
    let path = PathBuf::from(path);
    (matches!(kind, "100644" | "100755") && super::library::is_markdown(&path))
        .then(|| (path, oid.to_owned()))
}

fn restrict_environment(command: &mut Command) {
    for name in REDIRECTING {
        command.env_remove(name);
    }
    for (name, _) in std::env::vars_os() {
        if name.as_encoded_bytes().starts_with(b"GIT_TRACE") {
            command.env_remove(name);
        }
    }
}

fn prepare_ref(
    input: &mut impl Write,
    output: &mut impl BufRead,
    reference: &str,
    new: &str,
    old: &str,
) -> Option<()> {
    write!(
        input,
        "start\0option no-deref\0update {reference}\0{new}\0{old}\0prepare\0"
    )
    .ok()?;
    confirmed(output, "start: ok\n")?;
    confirmed(output, "prepare: ok\n")
}

fn confirmed(output: &mut impl BufRead, expected: &str) -> Option<()> {
    let mut line = String::new();
    output.read_line(&mut line).ok()?;
    (line == expected).then_some(())
}

fn absent(path: &Path) -> bool {
    fs::symlink_metadata(path).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
}

fn local_repository(dir: &Path) -> io::Result<bool> {
    if !metadata(dir)?.is_some_and(|meta| meta.is_dir()) || !local_shared_indexes(dir)? {
        return Ok(false);
    }
    if !metadata(&dir.join("HEAD"))?.is_some_and(|meta| meta.is_file()) {
        return Ok(false);
    }
    Ok(local_storage(dir)? && local_control_files(dir)?)
}

fn local_control_files(dir: &Path) -> io::Result<bool> {
    for name in ["index", "config", "packed-refs", "shallow"] {
        if metadata(&dir.join(name))?.is_some_and(|meta| !meta.is_file()) {
            return Ok(false);
        }
    }
    Ok(metadata(&dir.join("commondir"))?.is_none()
        && metadata(&dir.join("objects/info/alternates"))?.is_none())
}

fn local_storage(dir: &Path) -> io::Result<bool> {
    Ok(local_directory(&dir.join("refs"), false, false)?
        && local_directory(&dir.join("objects"), true, false)?
        && local_directory(&dir.join("logs"), true, true)?
        && local_directory(&dir.join("reftable"), false, true)?)
}

fn metadata(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(Some(meta)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn local_directory(path: &Path, single_link: bool, may_be_missing: bool) -> io::Result<bool> {
    let Some(meta) = metadata(path)? else {
        return Ok(may_be_missing);
    };
    if !meta.is_dir() {
        return Ok(false);
    }
    match directory_contents_are_local(path, single_link) {
        // Git maintenance takes away the folder of the last loose object it packs.
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(may_be_missing),
        local => local,
    }
}

fn directory_contents_are_local(path: &Path, single_link: bool) -> io::Result<bool> {
    for entry in fs::read_dir(path)? {
        if !local_entry(&entry?.path(), single_link)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn local_entry(path: &Path, single_link: bool) -> io::Result<bool> {
    // Git maintenance can release a lock while we are reading the directory.
    let Some(meta) = metadata(path)? else {
        return Ok(true);
    };
    if meta.is_dir() {
        return local_directory(path, single_link, true);
    }
    Ok(meta.is_file() && (!single_link || has_one_name(path, wait_for_git)?))
}

/// How many times a file with two names is looked at before it is taken for one shared with another repository.
const LOOKS: usize = 10;

fn wait_for_git() {
    std::thread::sleep(std::time::Duration::from_millis(5));
}

/// Whether the file belongs to this repository alone: it has one name, or is gone. Git writes an object under a temporary name,
/// links it to its own and removes the first, so for a moment it has two; `pause` lets that moment pass between two looks.
fn has_one_name(path: &Path, mut pause: impl FnMut()) -> io::Result<bool> {
    for look in 0..LOOKS {
        if look > 0 {
            pause();
        }
        if metadata(path)?.is_none_or(|meta| meta.nlink() == 1) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Git appends to reflogs and updates the timestamps of reused objects and shared indexes.
fn local_shared_indexes(dir: &Path) -> io::Result<bool> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry
            .file_name()
            .as_encoded_bytes()
            .starts_with(b"sharedindex.")
            && metadata(&entry.path())?.is_some_and(|meta| !meta.is_file() || meta.nlink() != 1)
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Runs the command, feeding it `input` when it takes any, and returns what it printed; none when it failed.
fn output(command: &mut Command, input: Option<&[u8]>) -> Option<Vec<u8>> {
    if input.is_some() {
        command.stdin(Stdio::piped());
    }
    command.stderr(Stdio::piped());
    let mut child = command.spawn().noted("git", "not-started")?;
    let feed = child.stdin.take().zip(input);
    // Git answers while it is fed: with both ends in one thread each could wait for the other.
    let (fed, finished) = std::thread::scope(|scope| {
        let feeding = feed.map(|(mut stdin, bytes)| scope.spawn(move || stdin.write_all(bytes)));
        let finished = child.wait_with_output();
        let broken = |_| Err(io::ErrorKind::Other.into());
        let fed = feeding.map_or(Ok(()), |feeding| feeding.join().unwrap_or_else(broken));
        (fed, finished)
    });
    let finished = finished.noted("git", "not-heard")?;
    if !finished.status.success() {
        note_refusal(command, finished.status.code(), &finished.stderr);
        return None;
    }
    fed.noted("git", "not-fed")?;
    Some(finished.stdout)
}

/// Writes that git failed: what it was asked, its exit code and which of its own words it said first. An exit of 1 is only its
/// way of answering no.
fn note_refusal(command: &Command, code: Option<i32>, stderr: &[u8]) {
    if code == Some(1) {
        return;
    }
    let said = String::from_utf8_lossy(stderr);
    let asked = command
        .get_args()
        .filter_map(|arg| arg.to_str())
        .find(|arg| GIT_ASKS.contains(arg));
    let line = Line::named("git", asked.unwrap_or("other"))
        .code("failed")
        .num("exit", code.unwrap_or(-1))
        .word("says", git_kind(said.lines().next().unwrap_or_default()));
    note(Level::Warn, line);
}

/// The things Vivarium asks of git: a failure is named by one of these.
const GIT_ASKS: [&str; 18] = [
    "init",
    "add",
    "commit-tree",
    "write-tree",
    "read-tree",
    "update-index",
    "update-ref",
    "hash-object",
    "cat-file",
    "ls-tree",
    "log",
    "rev-parse",
    "rev-list",
    "diff-tree",
    "symbolic-ref",
    "config",
    "check-ignore",
    "repack",
];

/// The identity the space's configuration holds, when it has both a name and an address; `fallback` otherwise.
pub(crate) fn identity(git: &Git, fallback: Identity) -> Identity {
    let configured = |key: &str| {
        git.read(&["config", "--get", key], &[])
            .and_then(|out| String::from_utf8(out).ok())
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty())
    };
    match (configured("user.name"), configured("user.email")) {
        (Some(name), Some(email)) => Identity { name, email },
        _ => fallback,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Tested = Result<(), Box<dyn std::error::Error>>;

    /// A repository with an object as git leaves it halfway through writing it: under its own name and a temporary one.
    fn half_written() -> Result<(tempfile::TempDir, PathBuf, PathBuf), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        Git::new(space.path()).init()?;
        let folder = space.path().join(".git/objects/ab");
        fs::create_dir_all(&folder)?;
        let (temporary, object) = (folder.join("tmp_obj_x"), folder.join("cdef"));
        fs::write(&temporary, "an object")?;
        fs::hard_link(&temporary, &object)?;
        Ok((space, temporary, object))
    }

    #[test]
    fn head_is_read_without_git_from_a_loose_ref_a_packed_one_and_a_commit() -> Tested {
        let space = tempfile::tempdir()?;
        Git::new(space.path()).init()?;
        assert_eq!(head_at(space.path()), None, "there is no version yet");
        let [first, second] = ["a".repeat(40), "b".repeat(40)];
        let dir = space.path().join(".git");
        fs::write(
            dir.join("packed-refs"),
            format!("# pack-refs\n{first} refs/heads/main\n"),
        )?;
        assert_eq!(head_at(space.path()), Some(first));
        fs::write(dir.join("refs/heads/main"), format!("{second}\n"))?;
        assert_eq!(head_at(space.path()), Some(second.clone()));
        fs::write(dir.join("HEAD"), format!("{second}\n"))?;
        assert_eq!(head_at(space.path()), Some(second));
        fs::write(dir.join("HEAD"), "ref: ../outside\n")?;
        assert_eq!(head_at(space.path()), None);
        Ok(())
    }

    #[test]
    fn many_blobs_are_read_at_once_whole_and_without_the_ones_it_does_not_hold() -> Tested {
        let space = tempfile::tempdir()?;
        let git = Git::new(space.path());
        git.init()?;
        let git = Git::new(space.path());
        // More than a pipe holds, with lines that look like git's own and one with nothing.
        let mut texts: Vec<String> = (0..300)
            .map(|number| format!("{number} blob 7\nñandú {}\n", "así ".repeat(300)))
            .collect();
        texts.push(String::new());
        let mut asked = Vec::new();
        for text in &texts {
            let file = space.path().join("text.md");
            fs::write(&file, text)?;
            let id = git.write(&["hash-object", "-w", "text.md"], &[], Writing::default());
            asked.push(String::from_utf8(id.ok_or("no id")?)?.trim().to_owned());
        }
        let held = asked.clone();
        asked.insert(1, "0123456789012345678901234567890123456789".to_owned());
        let told = git.blobs(asked);
        let expected: Vec<(String, Vec<u8>)> = held
            .into_iter()
            .zip(texts.into_iter().map(String::into_bytes))
            .collect();
        assert_eq!(told.len(), expected.len());
        assert!(told == expected);
        assert!(git.blobs(Vec::new()).is_empty());
        // A name is not an id, however git would read it, and neither is an id with a line break in it.
        let named = vec![
            "HEAD:text.md".to_owned(),
            format!("{}\nHEAD", "0".repeat(40)),
        ];
        assert!(git.blobs(named).is_empty());
        Ok(())
    }

    #[test]
    fn git_is_fed_and_heard_at_once_when_both_are_more_than_a_pipe_holds() -> Tested {
        let space = tempfile::tempdir()?;
        Git::new(space.path()).init()?;
        let git = Git::new(space.path());
        let asked: String = (0..6000).map(|number| format!("{number:040x}\n")).collect();
        let (tell, told) = std::sync::mpsc::channel();
        // Apart, with a deadline: each waiting for the other would never end.
        std::thread::spawn(move || {
            let writing = Writing {
                input: Some(asked.as_bytes()),
                ..Writing::default()
            };
            tell.send(git.write(&["cat-file", "--batch-check"], &[], writing))
        });
        let told = told
            .recv_timeout(std::time::Duration::from_secs(20))?
            .ok_or("git refused")?;
        assert_eq!(String::from_utf8(told)?.lines().count(), 6000);
        Ok(())
    }

    #[test]
    fn an_object_git_is_writing_is_no_file_shared_with_another_repository() -> Tested {
        let (_space, temporary, object) = half_written()?;
        let mut pauses = 0;
        let alone = has_one_name(&object, || {
            pauses += 1;
            let _ = fs::remove_file(&temporary);
        })?;
        assert!(alone);
        assert_eq!(pauses, 1);
        assert!(
            has_one_name(&temporary, || ())?,
            "the temporary name is gone"
        );
        Ok(())
    }

    #[test]
    fn a_space_keeps_versions_while_git_writes_and_not_when_its_objects_are_shared() -> Tested {
        let (space, temporary, _object) = half_written()?;
        // Nobody takes the second name away: the object is shared, and the repository is not the author's alone.
        assert!(!Git::new(space.path()).keeps());
        fs::remove_file(&temporary)?;
        assert!(Git::new(space.path()).keeps());
        Ok(())
    }
}

#[cfg(test)]
mod header_tests {
    use super::{blobs_told, header};

    #[test]
    fn e126_only_a_header_is_taken_for_one() {
        let id = "a".repeat(40);
        assert_eq!(
            header(&format!("{id} blob 3")),
            Some((id.as_str(), "blob", 3))
        );
        for line in [
            "x 12 missing",
            "a b 12",
            &format!("{id} missing"),
            &format!("{id} blob 3 more"),
        ] {
            assert_eq!(header(line), None, "{line}");
        }
        let told = format!("odd blob 9\nHEAD:a 4 missing\n{id} blob 2\nhi\n");
        assert_eq!(blobs_told(told.as_bytes()), [(id, b"hi".to_vec())]);
    }
}
