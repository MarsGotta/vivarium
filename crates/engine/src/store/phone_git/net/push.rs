//! Sending to the copy. A ref there is only ever moved forward: what it holds that this side has not is brought first.

use std::io::{Read, Seek, SeekFrom, Write as _};

use git2::{Oid, Repository};

use super::super::super::cloud::RemoteError;
use super::link::{Link, Service};
use super::pkt::{self, FLUSH};

fn failed<T>(_: T) -> RemoteError {
    RemoteError::Failed
}

/// The ref a line names; none for the line an empty repository says instead.
fn named(line: &str) -> Result<Option<(Oid, String)>, RemoteError> {
    // The first line says after a NUL what the server can do.
    let line = line.split('\0').next().unwrap_or_default();
    let (id, name) = line.split_once(' ').ok_or(RemoteError::Failed)?;
    let id = Oid::from_str(id).map_err(failed)?;
    Ok((!id.is_zero()).then(|| (id, name.to_owned())))
}

/// The refs the copy would let be moved, each where it is.
fn advertised(link: &Link) -> Result<Vec<(Oid, String)>, RemoteError> {
    let mut told = link.advertised(Service::Receive)?;
    let mut found = Vec::new();
    let mut first = true;
    let mut marks = 0;
    while let Some(packet) = pkt::next(&mut told)? {
        match packet.text() {
            Some(line) if line.starts_with('#') => {}
            Some(line) => {
                first = false;
                found.extend(named(line)?);
            }
            // Over http the service is named first, and a mark parts that from the refs.
            None => {
                marks += 1;
                if !first || marks > 1 {
                    return Ok(found);
                }
            }
        }
    }
    Err(RemoteError::Offline)
}

/// The objects `new` needs and the copy has not, written to a file of their own.
fn pack(
    repo: &Repository,
    new: Oid,
    there: &[(Oid, String)],
    file: &mut std::fs::File,
) -> Result<(), RemoteError> {
    let mut walk = repo.revwalk().map_err(failed)?;
    walk.push(new).map_err(failed)?;
    for (id, _) in there {
        // One this side has not got says nothing about what is shared.
        let _ = walk.hide(*id);
    }
    let mut builder = repo.packbuilder().map_err(failed)?;
    builder.insert_walk(&mut walk).map_err(failed)?;
    let mut written = Ok(());
    builder
        .foreach(|chunk| {
            written = file.write_all(chunk);
            written.is_ok()
        })
        .map_err(failed)?;
    written.map_err(failed)
}

/// Why the server did not take it, from its own words.
fn refused(reason: &str) -> RemoteError {
    let says = |words: &[&str]| words.iter().any(|word| reason.contains(word));
    if says(&[
        "non-fast-forward",
        "fetch first",
        "cannot lock ref",
        "stale info",
        "failed to lock",
    ]) {
        RemoteError::Behind
    } else if says(&["No space left", "quota"]) {
        RemoteError::NoRoom
    } else {
        RemoteError::Failed
    }
}

/// Reads the server's report: the pack was opened and the ref moved.
fn report(told: &mut dyn Read, reference: &str) -> Result<(), RemoteError> {
    let mut unpacked = false;
    while let Some(packet) = pkt::next(told)? {
        let Some(line) = packet.text() else { break };
        if let Some(how) = line.strip_prefix("unpack ") {
            if how != "ok" {
                return Err(refused(how));
            }
            unpacked = true;
        } else if let Some(why) = line.strip_prefix("ng ") {
            return Err(refused(why));
        } else if unpacked && line.strip_prefix("ok ") == Some(reference) {
            return Ok(());
        }
    }
    Err(RemoteError::Offline)
}

/// Whether the copy's ref can go from `old` to `new` without losing anything: the server itself would take it back or aside.
fn forward(repo: &Repository, old: Oid, new: Oid) -> bool {
    old.is_zero() || repo.graph_descendant_of(new, old).unwrap_or(false)
}

/// The request that moves `to`, with what the copy lacks, in a file of its own; and its length.
fn request(
    repo: &Repository,
    there: &[(Oid, String)],
    (old, new): (Oid, Oid),
    to: &str,
) -> Result<(std::fs::File, u64), RemoteError> {
    let mut body = tempfile::tempfile().map_err(failed)?;
    let mut head = Vec::new();
    pkt::line(
        &mut head,
        &format!("{old} {new} {to}\0report-status agent=vivarium\n"),
    );
    head.extend(FLUSH);
    body.write_all(&head).map_err(failed)?;
    pack(repo, new, there, &mut body)?;
    let length = body.stream_position().map_err(failed)?;
    body.seek(SeekFrom::Start(0)).map_err(failed)?;
    Ok((body, length))
}

/// `push` of one `from:to`.
pub(super) fn push(repo: &Repository, link: &Link, spec: &str) -> Result<Vec<u8>, RemoteError> {
    let (from, to) = spec.split_once(':').ok_or(RemoteError::Failed)?;
    let new = repo.revparse_single(from).map_err(failed)?.id();
    let there = advertised(link)?;
    let held = there.iter().find(|(_, name)| name == to);
    let old = held.map_or(Oid::ZERO_SHA1, |(id, _)| *id);
    if old == new {
        return Ok(Vec::new());
    }
    if !forward(repo, old, new) {
        return Err(RemoteError::Behind);
    }
    let (mut body, length) = request(repo, &there, (old, new), to)?;
    let mut told = link.send(Service::Receive, &mut body, length)?;
    report(&mut told, to)?;
    Ok(Vec::new())
}
