//! Child processes always leave through a wait, including cancellation and timeouts.

use std::ffi::{OsStr, OsString};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::process::{ExitStatus, Stdio};
use std::time::Duration;

use rustix::process::{Pid, Signal, kill_process_group};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, Command};
use tokio_util::sync::CancellationToken;

const ENVIRONMENT: [&str; 4] = ["HOME", "USER", "LANG", "TMPDIR"];

pub(in crate::ai) fn command(program: impl AsRef<OsStr>, path: &OsStr) -> Command {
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
        .process_group(0)
        .kill_on_drop(true);
    command
}

pub(in crate::ai) async fn login_path(
    stop: &CancellationToken,
    timeout: Duration,
) -> io::Result<OsString> {
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let shell = login_shell(&inherited, stop, timeout).await?;
    let mut command = command(&shell, &inherited);
    command
        .env("SHELL", shell)
        .args(["-ilc", r#"printf '\000%s\000' "$PATH""#]);
    let (exit, stdout) = output(&mut command, stop, timeout).await?;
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

pub(in crate::ai) async fn status_output(
    command: &mut Command,
    stop: &CancellationToken,
    timeout: Duration,
) -> io::Result<(ExitStatus, Vec<u8>)> {
    let mut child = spawn(command.stdout(Stdio::null()).stderr(Stdio::piped()), stop)?;
    let result = tokio::select! {
        biased;
        () = stop.cancelled() => Err(io::ErrorKind::Interrupted.into()),
        result = tokio::time::timeout(timeout, async {
            let mut stream = child.stderr.take().ok_or_else(|| io::Error::other("missing child stderr"))?;
            let mut bytes = Vec::new();
            stream.read_to_end(&mut bytes).await?;
            Ok((child.wait().await?, bytes))
        }) => result.map_err(io::Error::other).and_then(|result| result),
    };
    if result.is_err() {
        terminate(&mut child).await;
    }
    result
}

pub(in crate::ai) async fn output(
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
    let result = tokio::select! {
        biased;
        () = stop.cancelled() => Err(io::ErrorKind::Interrupted.into()),
        result = tokio::time::timeout(timeout, collect(&mut child, input)) => {
            result.map_err(io::Error::other).and_then(|result| result)
        }
    };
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

pub(in crate::ai) fn spawn(command: &mut Command, stop: &CancellationToken) -> io::Result<Child> {
    if stop.is_cancelled() {
        return Err(io::ErrorKind::Interrupted.into());
    }
    command.spawn()
}

pub(in crate::ai) async fn terminate(child: &mut Child) {
    if let Some(pid) = child
        .id()
        .and_then(|id| i32::try_from(id).ok())
        .and_then(Pid::from_raw)
    {
        let _ = kill_process_group(pid, Signal::KILL);
    }
    let _ = child.kill().await;
}
