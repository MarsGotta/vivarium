//! Asking the copy what it holds and bringing it, in git's protocol, version 2.

use std::io::{Read, Write as _};

use git2::{Oid, Repository};

use super::super::super::cloud::RemoteError;
use super::Asked;
use super::link::{Link, Service};
use super::pkt::{self, DELIMITER, FLUSH, Packet};

/// The most one answer may bring.
const LIMIT: u64 = 4 * 1024 * 1024 * 1024;
/// How many of the versions this side has are told to the copy.
const HAVES: usize = 512;
/// What deepens a history until it is whole.
const WHOLE: &str = "deepen 2147483647\n";

fn failed<T>(_: T) -> RemoteError {
    RemoteError::Failed
}

/// What the server can do, of what is asked of it.
struct Server {
    filter: bool,
}

/// Greets the server, which must speak version 2.
fn greeted(link: &Link) -> Result<Server, RemoteError> {
    let mut told = link.advertised(Service::Upload)?;
    let mut version = false;
    let mut filter = false;
    let mut marks = 0;
    while let Some(packet) = pkt::next(&mut told)? {
        let Some(line) = packet.text() else {
            marks += 1;
            // Over http the service is named first, and a mark parts that from the rest.
            if version || marks > 1 {
                break;
            }
            continue;
        };
        version |= line == "version 2";
        if let Some(what) = line.strip_prefix("fetch=") {
            filter = what.split(' ').any(|one| one == "filter");
        }
    }
    if !version {
        return Err(RemoteError::Failed);
    }
    Ok(Server { filter })
}

fn command(name: &str) -> Vec<u8> {
    let mut body = Vec::new();
    pkt::line(&mut body, &format!("command={name}\n"));
    pkt::line(&mut body, "agent=vivarium\n");
    body.extend(DELIMITER);
    body
}

fn ask(link: &Link, mut body: Vec<u8>) -> Result<Box<dyn Read>, RemoteError> {
    body.extend(FLUSH);
    let length = body.len() as u64;
    link.send(Service::Upload, &mut body.as_slice(), length)
}

/// The refs of the copy whose names begin as asked.
fn refs(link: &Link, prefixes: &[&str]) -> Result<Vec<(Oid, String)>, RemoteError> {
    greeted(link)?;
    let mut body = command("ls-refs");
    for prefix in prefixes {
        pkt::line(&mut body, &format!("ref-prefix {prefix}\n"));
    }
    let mut told = ask(link, body)?;
    let mut found = Vec::new();
    while let Some(packet) = pkt::next(&mut told)? {
        let Some(line) = packet.text() else {
            return Ok(found);
        };
        let mut words = line.split(' ');
        let id = words.next().and_then(|id| Oid::from_str(id).ok());
        let name = words.next().ok_or(RemoteError::Failed)?;
        found.push((id.ok_or(RemoteError::Failed)?, name.to_owned()));
    }
    Err(RemoteError::Offline)
}

/// As `ls-remote --heads --tags` says them.
pub(super) fn heads(link: &Link) -> Result<Vec<u8>, RemoteError> {
    let mut told = Vec::new();
    for (id, name) in refs(link, &["refs/heads/", "refs/tags/"])? {
        writeln!(told, "{id}\t{name}").map_err(failed)?;
    }
    Ok(told)
}

/// What one request brings.
#[derive(Default)]
struct Wanted {
    wants: Vec<Oid>,
    haves: Vec<Oid>,
    deepen: Option<&'static str>,
    filter: bool,
}

fn shallow(repo: &Repository) -> Vec<String> {
    let listed = std::fs::read_to_string(repo.path().join("shallow")).unwrap_or_default();
    listed.lines().map(str::to_owned).collect()
}

/// Keeps git's note of where the history that is here begins.
fn note_shallow(repo: &Repository, began: &[String], ended: &[String]) -> Result<(), RemoteError> {
    if began.is_empty() && ended.is_empty() {
        return Ok(());
    }
    // They come from the server and are written into the repository: only what is an id gets that far.
    if began
        .iter()
        .any(|id| id.len() != 40 || Oid::from_str(id).is_err())
    {
        return Err(RemoteError::Failed);
    }
    let mut now = shallow(repo);
    now.retain(|id| !ended.contains(id));
    let new: Vec<_> = began
        .iter()
        .filter(|id| !now.contains(id))
        .cloned()
        .collect();
    now.extend(new);
    let file = repo.path().join("shallow");
    if now.is_empty() {
        return std::fs::remove_file(file).map_err(failed);
    }
    std::fs::write(file, now.join("\n") + "\n").map_err(failed)
}

fn request(repo: &Repository, server: &Server, wanted: &Wanted) -> Vec<u8> {
    let mut body = command("fetch");
    pkt::line(&mut body, "ofs-delta\n");
    pkt::line(&mut body, "no-progress\n");
    for id in shallow(repo) {
        pkt::line(&mut body, &format!("shallow {id}\n"));
    }
    if let Some(deepen) = wanted.deepen {
        pkt::line(&mut body, deepen);
    }
    if wanted.filter && server.filter {
        pkt::line(&mut body, "filter blob:none\n");
    }
    for id in &wanted.wants {
        pkt::line(&mut body, &format!("want {id}\n"));
    }
    for id in &wanted.haves {
        pkt::line(&mut body, &format!("have {id}\n"));
    }
    pkt::line(&mut body, "done\n");
    body
}

/// The objects of the answer, kept in the repository as they arrive: a pack that is cut is not kept.
fn keep_pack(repo: &Repository, told: &mut dyn Read) -> Result<(), RemoteError> {
    let odb = repo.odb().map_err(failed)?;
    let mut pack = odb.packwriter().map_err(failed)?;
    let mut brought = 0_u64;
    loop {
        let Some(packet) = pkt::next(told)? else {
            return Err(RemoteError::Offline);
        };
        let Packet::Data(data) = packet else { break };
        brought += data.len() as u64;
        match data.split_first() {
            Some((1, bytes)) if brought <= LIMIT => pack.write_all(bytes).map_err(failed)?,
            Some((2, _)) => {}
            _ => return Err(RemoteError::Failed),
        }
    }
    pack.commit().map(drop).map_err(failed)
}

/// Brings what `wanted` says, noting where the history begins when it says.
fn bring(repo: &Repository, link: &Link, wanted: &Wanted) -> Result<(), RemoteError> {
    let server = greeted(link)?;
    let mut told = ask(link, request(repo, &server, wanted))?;
    let (mut began, mut ended) = (Vec::new(), Vec::new());
    while let Some(packet) = pkt::next(&mut told)? {
        let Some(line) = packet.text() else { continue };
        if line == "packfile" {
            keep_pack(repo, &mut told)?;
            return note_shallow(repo, &began, &ended);
        }
        if let Some(id) = line.strip_prefix("shallow ") {
            began.push(id.to_owned());
        } else if let Some(id) = line.strip_prefix("unshallow ") {
            ended.push(id.to_owned());
        }
    }
    Err(RemoteError::Offline)
}

/// The newest versions this side has, from where its refs are.
fn haves(repo: &Repository) -> Vec<Oid> {
    let Ok(mut walk) = repo.revwalk() else {
        return Vec::new();
    };
    // Each one that is not there yet, as `HEAD` on a new repository, is passed over.
    let _ = walk.push_head();
    let _ = walk.push_glob("refs/*");
    let _ = walk.set_sorting(git2::Sort::TIME);
    walk.filter_map(Result::ok).take(HAVES).collect()
}

/// The refs a refspec `+from:to` takes, each with the name it gets here.
fn taken(found: &[(Oid, String)], spec: &str) -> Result<Vec<(Oid, String)>, RemoteError> {
    let (from, to) = spec
        .trim_start_matches('+')
        .split_once(':')
        .ok_or(RemoteError::Failed)?;
    let all: Vec<_> = found
        .iter()
        .filter_map(|(id, name)| match from.strip_suffix('*') {
            Some(prefix) => {
                let rest = name.strip_prefix(prefix)?;
                Some((*id, to.replace('*', rest)))
            }
            None => (name == from).then(|| (*id, to.to_owned())),
        })
        .collect();
    // One named ref that the copy has not is what git refuses.
    if all.is_empty() && !from.ends_with('*') {
        return Err(RemoteError::Failed);
    }
    Ok(all)
}

/// What has to be asked for so that the refs can point where the copy's do.
fn wanted_for(
    repo: &Repository,
    asked: &Asked<'_>,
    all: &[(Oid, String)],
) -> Result<Wanted, RemoteError> {
    let odb = repo.odb().map_err(failed)?;
    let depth = asked.flags.contains(&"--depth=1");
    let unshallow = asked.flags.contains(&"--unshallow");
    let lacking = all.iter().map(|(id, _)| *id);
    let deepen = match (depth, unshallow) {
        (true, _) => Some("deepen 1\n"),
        (_, true) => Some(WHOLE),
        _ => None,
    };
    Ok(Wanted {
        wants: lacking.filter(|id| unshallow || !odb.exists(*id)).collect(),
        // A history asked anew by its depth is not told what is here.
        haves: match deepen {
            Some(_) => Vec::new(),
            None => haves(repo),
        },
        deepen,
        filter: asked.flags.contains(&"--filter=blob:none"),
    })
}

/// Brings the refs named, moves the ones here to them.
fn fetch_refs(
    repo: &Repository,
    link: &Link,
    asked: &Asked<'_>,
    specs: &[&str],
) -> Result<(), RemoteError> {
    let found = refs(link, &["refs/"])?;
    let mut all = Vec::new();
    for spec in specs {
        all.extend(taken(&found, spec)?);
    }
    let wanted = wanted_for(repo, asked, &all)?;
    if !wanted.wants.is_empty() {
        bring(repo, link, &wanted)?;
    }
    for (id, name) in all {
        repo.reference(&name, id, true, "vivarium")
            .map_err(failed)?;
    }
    Ok(())
}

/// `fetch`: the refs named after the remote, or with `--stdin` the objects named on the input.
pub(super) fn fetch(
    repo: &Repository,
    link: &Link,
    asked: &Asked<'_>,
    input: &[u8],
) -> Result<Vec<u8>, RemoteError> {
    if !asked.flags.contains(&"--stdin") {
        let specs = asked.words.get(1..).unwrap_or_default();
        fetch_refs(repo, link, asked, specs)?;
        return Ok(Vec::new());
    }
    let wants = std::str::from_utf8(input)
        .map_err(failed)?
        .lines()
        .map(|id| Oid::from_str(id).map_err(failed))
        .collect::<Result<Vec<_>, _>>()?;
    let wanted = Wanted {
        wants,
        filter: true,
        ..Wanted::default()
    };
    bring(repo, link, &wanted)?;
    Ok(Vec::new())
}
