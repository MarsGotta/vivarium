//! Child processes always leave through a wait, including cancellation and timeouts, and none outlives Vivarium.

use std::ffi::{OsStr, OsString};
use std::io;
use std::ops::{Deref, DerefMut};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::time::{Duration, SystemTime};

use rustix::process::{Pid, Signal, kill_process_group};
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, Command};
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

use crate::team::assistants::limits::SHELL_TIMEOUT;

const ENVIRONMENT: [&str; 4] = ["HOME", "USER", "LANG", "TMPDIR"];

/// Where the runs have their folders, and how the name of each begins.
const RUNS: &str = "/private/tmp";
const RUN: &str = "vivarium-run-";

/// A program at work, in the group of its watcher with whatever it starts itself. When it is dropped nothing of it is left.
pub(super) struct Program {
    child: Child,
    watcher: Watcher,
}

impl Deref for Program {
    type Target = Child;

    fn deref(&self) -> &Child {
        &self.child
    }
}

impl DerefMut for Program {
    fn deref_mut(&mut self) -> &mut Child {
        &mut self.child
    }
}

/// What ends a program when Vivarium cannot, because it was killed or crashed: a shell that leads the program's group and reads a
/// pipe only Vivarium holds. The pipe closes when Vivarium goes, however it goes, and the shell kills the group.
struct Watcher(std::process::Child);

impl Watcher {
    fn start() -> io::Result<Self> {
        std::process::Command::new("/bin/sh")
            .args(["-c", "read -r _; kill -KILL 0"])
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .map(Self)
    }

    fn group(&self) -> Pid {
        Pid::from_child(&self.0)
    }

    fn end_group(&self) {
        let _ = kill_process_group(self.group(), Signal::KILL);
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        self.end_group();
        // The number of the group is not given to another one until its leader has been waited for.
        let _ = self.0.wait();
    }
}

/// Where a program is, by the `PATH` of the author's login shell, which is kept while the program is still there.
#[derive(Default)]
pub(super) struct Finder(Mutex<Option<OsString>>);

impl Finder {
    /// Where the program called `name` is, and the `PATH` to run it with.
    pub(super) async fn find(
        &self,
        name: &str,
        stop: &CancellationToken,
    ) -> io::Result<(PathBuf, OsString)> {
        let mut cached = tokio::select! {
            biased;
            () = stop.cancelled() => return Err(io::ErrorKind::Interrupted.into()),
            cache = self.0.lock() => cache,
        };
        if let Some(path) = cached.as_deref()
            && let Some(program) = executable(path, name)
        {
            return Ok((program, path.to_owned()));
        }
        *cached = None;
        let path = login_path(stop, SHELL_TIMEOUT)
            .await
            .map_err(io::Error::other)?;
        let program = executable(&path, name).ok_or(io::ErrorKind::NotFound)?;
        *cached = Some(path.clone());
        Ok((program, path))
    }

    /// Whether the program called `name` is on this Mac.
    pub(super) async fn installed(&self, name: &str, stop: &CancellationToken) -> bool {
        !matches!(self.find(name, stop).await, Err(error) if error.kind() == io::ErrorKind::NotFound)
    }

    /// Has the runs of a test start what is found in `folder`.
    #[cfg(test)]
    pub(super) fn found_in(&self, folder: &Path) {
        *self.0.blocking_lock() = Some(folder.as_os_str().to_owned());
    }
}

fn executable(path: &OsStr, name: &str) -> Option<PathBuf> {
    std::env::split_paths(path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(name))
        .find(|file| {
            file.metadata()
                .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        })
}

/// The empty folder a program works in for one run of that `kind`. It is far from the author's, and goes with the run.
pub(super) fn run_folder(kind: &str) -> io::Result<TempDir> {
    tempfile::Builder::new()
        .prefix(&format!("{RUN}{kind}-"))
        .tempdir_in(RUNS)
}

/// Removes the folders of the runs that were cut short with Vivarium. One of the last day may be of another Vivarium, at work.
pub(crate) fn clear_run_folders() {
    let day = Duration::from_secs(24 * 60 * 60);
    for folder in untouched(Path::new(RUNS), RUN, day) {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// What is in `folder`, has a name that begins like `name` and has not been touched for `age`.
pub(super) fn untouched(folder: &Path, name: &str, age: Duration) -> Vec<PathBuf> {
    let now = SystemTime::now();
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    entries
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(name))
        .filter(|entry| {
            let modified = entry.metadata().and_then(|meta| meta.modified());
            modified.is_ok_and(|at| now.duration_since(at).unwrap_or_default() >= age)
        })
        .map(|entry| entry.path())
        .collect()
}

pub(super) fn command(program: impl AsRef<OsStr>, path: &OsStr) -> Command {
    let mut command = Command::new(program);
    command
        .env_clear()
        .envs(
            ENVIRONMENT
                .into_iter()
                .filter_map(|name| std::env::var_os(name).map(|value| (name, value))),
        )
        .env("PATH", path)
        .current_dir("/")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    command
}

async fn login_path(stop: &CancellationToken, timeout: Duration) -> io::Result<OsString> {
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let shell = login_shell(&inherited, stop, timeout).await?;
    let mut command = command(&shell, &inherited);
    command
        .env("SHELL", shell)
        .args(["-ilc", r#"printf '\000%s\000' "$PATH""#]);
    let (exit, stdout) = shell_output(&mut command, stop, timeout).await?;
    if !exit.success() {
        return Err(io::Error::other("the login shell could not report PATH"));
    }
    let mut fields = stdout.split(|byte| *byte == 0);
    fields.next();
    match (fields.next(), fields.next()) {
        (Some(path), Some(_)) => Ok(OsStr::from_bytes(path).to_owned()),
        _ => Err(io::Error::other("the login shell returned no PATH")),
    }
}

async fn login_shell(
    path: &OsStr,
    stop: &CancellationToken,
    timeout: Duration,
) -> io::Result<OsString> {
    if let Some(shell) =
        std::env::var_os("SHELL").filter(|shell| std::path::Path::new(shell).is_absolute())
    {
        return Ok(shell);
    }
    // A Finder launch may not inherit a shell variable. Use the account's configured shell.
    let uid = rustix::process::getuid().as_raw().to_string();
    let mut lookup = command("/usr/bin/dscacheutil", path);
    let (exit, stdout) = output(
        lookup.args(["-q", "user", "-a", "uid", &uid]),
        stop,
        timeout,
    )
    .await?;
    if exit.success()
        && let Some(shell) = stdout
            .split(|byte| *byte == b'\n')
            .find_map(|line| line.strip_prefix(b"shell: "))
        && std::path::Path::new(OsStr::from_bytes(shell)).is_absolute()
    {
        return Ok(OsStr::from_bytes(shell).to_owned());
    }
    Err(io::Error::other("no login shell is configured"))
}

/// What the author's own shell prints. One that does not answer is ended with all it started, but what the startup files of one
/// that did left running is hers and stays.
async fn shell_output(
    command: &mut Command,
    stop: &CancellationToken,
    timeout: Duration,
) -> io::Result<(ExitStatus, Vec<u8>)> {
    let mut shell = command.stdout(Stdio::piped()).process_group(0).spawn()?;
    let group = shell.id().and_then(|id| Pid::from_raw(id.try_into().ok()?));
    let result = within(stop, timeout, collect(&mut shell, &[])).await;
    if result.is_err() {
        let _ = group.map(|group| kill_process_group(group, Signal::KILL));
        let _ = shell.kill().await;
    }
    result.map(|(exit, stdout, _)| (exit, stdout))
}

pub(super) async fn status_output(
    command: &mut Command,
    stop: &CancellationToken,
    timeout: Duration,
) -> io::Result<(ExitStatus, Vec<u8>)> {
    let mut child = spawn(command.stdout(Stdio::null()).stderr(Stdio::piped()), stop)?;
    let result = within(stop, timeout, async {
        let mut stream = child
            .stderr
            .take()
            .ok_or_else(|| io::Error::other("missing child stderr"))?;
        let mut bytes = Vec::new();
        stream.read_to_end(&mut bytes).await?;
        Ok((child.wait().await?, bytes))
    })
    .await;
    if result.is_err() {
        terminate(&mut child).await;
    }
    result
}

/// Waits for what a program says, no longer than `timeout` and only until the run is stopped.
async fn within<T>(
    stop: &CancellationToken,
    timeout: Duration,
    said: impl Future<Output = io::Result<T>>,
) -> io::Result<T> {
    tokio::select! {
        biased;
        () = stop.cancelled() => Err(io::ErrorKind::Interrupted.into()),
        said = tokio::time::timeout(timeout, said) => said.map_err(io::Error::other)?,
    }
}

pub(super) async fn output(
    command: &mut Command,
    stop: &CancellationToken,
    timeout: Duration,
) -> io::Result<(ExitStatus, Vec<u8>)> {
    output_with_input(command, stop, timeout, &[]).await
}

pub(super) async fn output_with_input(
    command: &mut Command,
    stop: &CancellationToken,
    timeout: Duration,
    input: &[u8],
) -> io::Result<(ExitStatus, Vec<u8>)> {
    let (exit, stdout, _) = output_heard(command, stop, timeout, input).await?;
    Ok((exit, stdout))
}

/// As `output_with_input`, with what the child printed on stderr when the command pipes it.
pub(super) async fn output_heard(
    command: &mut Command,
    stop: &CancellationToken,
    timeout: Duration,
    input: &[u8],
) -> io::Result<(ExitStatus, Vec<u8>, Vec<u8>)> {
    let mut child = spawn(command.stdout(Stdio::piped()), stop)?;
    let result = within(stop, timeout, collect(&mut child, input)).await;
    if result.is_err() {
        terminate(&mut child).await;
    }
    result
}

async fn collect(child: &mut Child, input: &[u8]) -> io::Result<(ExitStatus, Vec<u8>, Vec<u8>)> {
    let pipe = child.stdin.take();
    let send = async move {
        if let Some(mut pipe) = pipe {
            pipe.write_all(input).await?;
        }
        Ok(())
    };
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("missing child stdout"))?;
    let stderr = child.stderr.take();
    let mut bytes = Vec::new();
    let mut errors = Vec::new();
    let hear = async {
        if let Some(mut stderr) = stderr {
            stderr.read_to_end(&mut errors).await?;
        }
        Ok(())
    };
    let _ = tokio::try_join!(stdout.read_to_end(&mut bytes), send, hear)?;
    Ok((child.wait().await?, bytes, errors))
}

pub(super) fn spawn(command: &mut Command, stop: &CancellationToken) -> io::Result<Program> {
    if stop.is_cancelled() {
        return Err(io::ErrorKind::Interrupted.into());
    }
    let watcher = Watcher::start()?;
    let child = command
        .process_group(watcher.group().as_raw_pid())
        .spawn()?;
    Ok(Program { child, watcher })
}

pub(super) async fn terminate(program: &mut Program) {
    program.watcher.end_group();
    let _ = program.child.kill().await;
}

/// What `read` makes of a started program, unless the run is stopped first. One that did not end `done` is ended with all
/// it started.
pub(super) async fn followed<S: PartialEq>(
    mut program: Program,
    stop: &CancellationToken,
    (stopped, done): (S, S),
    read: impl AsyncFnOnce(&mut Child) -> S,
) -> S {
    let stage = tokio::select! {
        biased;
        () = stop.cancelled() => stopped,
        stage = read(&mut program) => stage,
    };
    if stage != done {
        terminate(&mut program).await;
    }
    stage
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    /// Where the program of the test that kills Vivarium says who it is.
    const SAID: &str = "VIVARIUM_TEST_SAID";

    const LIMIT: Duration = Duration::from_secs(20);

    fn shell(script: &str) -> Command {
        let mut command = command("/bin/sh", OsStr::new("/usr/bin:/bin"));
        command.args(["-c", script]);
        command
    }

    fn processes(said: &str) -> Vec<Pid> {
        said.split_whitespace()
            .filter_map(|number| Pid::from_raw(number.parse().ok()?))
            .collect()
    }

    fn running(process: &Pid) -> bool {
        rustix::process::test_kill_process(*process).is_ok()
    }

    fn eventually(mut check: impl FnMut() -> bool) -> bool {
        let until = Instant::now() + LIMIT;
        while !check() {
            if Instant::now() > until {
                return false;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        true
    }

    /// Not a test of its own: it is Vivarium with a program at work, for the test that kills it.
    #[tokio::test]
    #[ignore = "the test that kills it runs it"]
    async fn vivarium_with_a_program_at_work() -> io::Result<()> {
        let mut program = shell(
            r#"/bin/sleep 60 & echo "$$ $!" > "$SAID.new"; /bin/mv "$SAID.new" "$SAID"; wait"#,
        );
        program.env("SAID", std::env::var_os(SAID).unwrap_or_default());
        let _program = spawn(&mut program, &CancellationToken::new())?;
        tokio::time::sleep(Duration::from_secs(60)).await;
        Ok(())
    }

    #[test]
    fn a_program_and_what_it_started_end_when_vivarium_is_killed() -> io::Result<()> {
        let folder = tempfile::tempdir()?;
        let said = folder.path().join("said");
        // A test is called by its path without the name of the crate.
        let (_, here) = module_path!().split_once("::").unwrap_or_default();
        let mut vivarium = std::process::Command::new(std::env::current_exe()?)
            .arg(format!("{here}::vivarium_with_a_program_at_work"))
            .args(["--exact", "--ignored"])
            .env(SAID, &said)
            .stdout(Stdio::null())
            .spawn()?;
        let started = eventually(|| Path::new(&said).exists());
        vivarium.kill()?;
        vivarium.wait()?;
        assert!(started, "the program never started");
        let programs = processes(&std::fs::read_to_string(&said)?);
        assert_eq!(programs.len(), 2);
        assert!(eventually(|| !programs.iter().any(running)));
        Ok(())
    }

    #[tokio::test]
    async fn what_a_program_leaves_running_ends_with_it() -> io::Result<()> {
        let mut program = shell("/bin/sleep 60 > /dev/null & echo $!");
        let (exit, said) = output(&mut program, &CancellationToken::new(), LIMIT).await?;
        let left = processes(&String::from_utf8_lossy(&said));
        assert!(exit.success());
        assert_eq!(left.len(), 1);
        assert!(eventually(|| !left.iter().any(running)));
        Ok(())
    }

    #[tokio::test]
    async fn what_the_shell_of_the_author_leaves_running_is_hers() -> io::Result<()> {
        let mut answers = shell("/bin/sleep 60 > /dev/null & echo $!");
        let (_, said) = shell_output(&mut answers, &CancellationToken::new(), LIMIT).await?;
        let hers = processes(&String::from_utf8_lossy(&said));
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(hers.iter().filter(|process| running(process)).count(), 1);
        for process in hers {
            rustix::process::kill_process(process, Signal::KILL)?;
        }
        Ok(())
    }

    #[tokio::test]
    async fn a_shell_that_never_answers_ends_with_all_it_started() -> io::Result<()> {
        let folder = tempfile::tempdir()?;
        let said = folder.path().join("said");
        let mut silent = shell(r#"/bin/sleep 60 & echo "$$ $!" > "$SAID"; wait"#);
        silent.env("SAID", &said);
        let limit = Duration::from_secs(1);
        let answer = shell_output(&mut silent, &CancellationToken::new(), limit).await;
        assert!(answer.is_err());
        let started = processes(&std::fs::read_to_string(&said)?);
        assert_eq!(started.len(), 2);
        assert!(eventually(|| !started.iter().any(running)));
        Ok(())
    }
}
