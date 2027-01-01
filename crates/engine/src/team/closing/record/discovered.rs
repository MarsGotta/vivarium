//! What a close proposes of «Quién lo sabe»: someone finds something out in the part, with the
//! sentence that shows it. It counts only when the author accepts it.

use std::io;
use std::path::Path;

use serde::Deserialize;
use vivarium_core::{
    Holds, Kit, Know, NewFact, READER, add_fact, happened, place, read_properties, split,
};

use crate::base::error::EngineError;
use crate::base::random;
use crate::kit;
use crate::roots;
use crate::roots::additions::href;
use crate::store::decisions::CloseStatus;
use crate::store::{self, Directory, Store};
use crate::story::discoveries::label;
use crate::team::closing::record::{Record, invalid};
use crate::team::closing::run::DiscoveryProposal;
use crate::team::payload::{CloseKind, CloseProposal, FoundOut};
use crate::tree;

fn refused(why: &str) -> EngineError {
    EngineError::Invalid(why.to_owned())
}

/// A root the team may read, with its name. One kept from the team does not exist for it.
fn visible(work: &Directory, asked: &str) -> Result<(String, String, String), EngineError> {
    roots::root_sources(work)
        .into_iter()
        .filter(|one| !roots::kept_from_team(work, &one.id))
        .find(|one| one.id == asked || one.name == asked)
        .map(|one| (one.id, one.name, one.source))
        .ok_or_else(|| refused("there is no root of that name in this work (see list_roots)"))
}

/// How the root's header writes who is asked about, with their name.
fn person(
    work: &Directory,
    root: &str,
    asked: &str,
) -> Result<(String, Option<String>), EngineError> {
    if asked == READER {
        return Ok((READER.to_owned(), None));
    }
    let (id, name, _) = visible(work, asked)?;
    Ok((href(root, &id), Some(name)))
}

/// The first property of the root that holds who knows.
fn knowing(source: &str) -> Result<String, EngineError> {
    if roots::old_said(source) {
        return Err(refused(
            "who knows that root is written in a way Vivarium cannot turn to its new format, so nothing can be added to it; go on with the rest",
        ));
    }
    read_properties(split(source).front)
        .into_iter()
        .find(|one| one.holds == Holds::WhoKnows)
        .map(|one| one.name)
        .ok_or_else(|| refused("that root does not keep who knows it"))
}

/// The link from the root to the part, and «borrador» while it is one.
fn note(work: &Directory, kit: &Kit, root: &str, branch: &str) -> Result<String, EngineError> {
    let nodes = tree::scan_open(work, kit);
    let at = nodes
        .iter()
        .position(|node| node.id == branch)
        .ok_or_else(|| EngineError::NotFound(branch.to_owned()))?;
    let note = format!("[{}]({})", label(&nodes, at), href(root, branch));
    if nodes[at].firm {
        return Ok(note);
    }
    Ok(format!("{note}, {}", kit::additions(kit).draft_note))
}

fn quoted(work: &Directory, branch: &str, quote: &str) -> Result<String, EngineError> {
    let bytes = work.read(Path::new(branch))?;
    let source = String::from_utf8(bytes).map_err(io::Error::other)?;
    let quote = quote.trim();
    if quote.is_empty() || !split(&source).body.contains(quote) {
        return Err(refused("quote one passage of the part exactly"));
    }
    Ok(quote.to_owned())
}

/// What a proposal asks for, once it is known to name roots the team reads and a passage of the part.
fn drafted(
    work: &Directory,
    (branch, kit): (&str, &Kit),
    change: &DiscoveryProposal,
) -> Result<(String, String, String, FoundOut), EngineError> {
    let (target, title, source) = visible(work, &change.root)?;
    // As accepting it does: a root she has not saved since the new format is turned to it then.
    knowing(&roots::turned(&source))?;
    let (who, name) = person(work, &target, &change.who)?;
    let quote = quoted(work, branch, &change.quote)?;
    let found = FoundOut {
        who,
        name,
        knows: change.knows,
        note: note(work, kit, &target, branch)?,
    };
    Ok((target, title, quote, found))
}

impl Record {
    /// Keeps who finds something out in the part that closes, for the author to decide.
    pub(super) fn discovered(
        &mut self,
        store: &mut Store,
        work: &Directory,
        (branch, kit): (&str, &Kit),
        change: &DiscoveryProposal,
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        let (target, title, quote, found) = drafted(work, (branch, kit), change)?;
        let replacement = format!("{}: {}", found.who, word(found.knows).word());
        if let Some(prior) = self.prior(&target, &quote, &replacement) {
            return Ok(prior);
        }
        let id = random::uuid()?;
        self.initialize()?.proposals.push(CloseProposal {
            id: id.clone(),
            target,
            title: Some(title),
            root_type: None,
            section: None,
            quote,
            replacement,
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind: CloseKind::Discovery,
            note: None,
            found: Some(found),
            by: None,
        });
        self.save(store)?;
        Ok(id)
    }
}

fn word(knows: bool) -> Know {
    if knows { Know::Knows } else { Know::Suspects }
}

/// What the author left in the card before accepting, when she changed anything in it. It travels
/// as the edited words of the decision.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Left {
    /// The character by root id, or `reader`.
    who: String,
    knows: bool,
    /// The part she put it in.
    part: String,
    /// Whether that part comes after the one closing, so that it is still to happen.
    later: bool,
}

/// What is to be written: what was proposed, or what she left in its place.
struct Wanted {
    who: String,
    know: Know,
    part: String,
    later: bool,
}

fn wanted(
    work: &Directory,
    branch: &str,
    proposal: &CloseProposal,
    edited: Option<&str>,
) -> Result<Wanted, EngineError> {
    let found = proposal.found.as_ref().ok_or_else(invalid)?;
    let Some(edited) = edited else {
        return Ok(Wanted {
            who: found.who.clone(),
            know: word(found.knows),
            part: branch.to_owned(),
            later: false,
        });
    };
    let left: Left = serde_json::from_str(edited).map_err(|_| invalid())?;
    if !left.part.starts_with("branches/") {
        return Err(refused("that is not a part of the work"));
    }
    work.read(Path::new(&left.part))?;
    Ok(Wanted {
        who: person(work, &proposal.target, &left.who)?.0,
        know: word(left.knows),
        part: left.part,
        later: left.later,
    })
}

/// The header with it said, as having happened or as what is to come.
fn said(front: &str, name: &str, wanted: &Wanted, at: &str) -> Result<String, EngineError> {
    let next = if wanted.later {
        place(front, name, &wanted.who, wanted.know, Some(at))
    } else {
        happened(front, name, &wanted.who, wanted.know, at)
    };
    next.ok_or_else(|| refused("the root's header cannot take this"))
}

/// The root's text once the author accepts, and the hash of what it holds now. The sentence is
/// written only when it stays in the part it was quoted from.
pub(super) fn accepted(
    work: &Directory,
    branch: &str,
    proposal: &CloseProposal,
    edited: Option<&str>,
) -> Result<(String, Option<String>), EngineError> {
    let found = proposal.found.as_ref().ok_or_else(invalid)?;
    let wanted = wanted(work, branch, proposal, edited)?;
    let bytes = work.read(Path::new(&proposal.target))?;
    let source = String::from_utf8(bytes).map_err(io::Error::other)?;
    let base = store::hash(source.as_bytes());
    let turned = roots::turned(&source);
    let name = knowing(&turned)?;
    let at = href(&proposal.target, &wanted.part);
    let front = said(split(&turned).front, &name, &wanted, &at)?;
    let text = vivarium_core::Document::parse(turned.clone())
        .with_front(&front)
        .source()
        .to_owned();
    if wanted.part != branch {
        return Ok((text, Some(base)));
    }
    let fact = NewFact {
        heading: &name,
        text: &proposal.quote,
        whole: false,
        quoted: true,
        note: &found.note,
    };
    Ok((add_fact(&text, &fact), Some(base)))
}
