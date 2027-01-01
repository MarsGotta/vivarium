//! What is checked of a proposal before the author is shown it: where it goes, that its words are
//! plain and fit their cap, that it is not a copy of one already waiting or of what is there, and the
//! hash of the entry it wants to change, which pins it. A proposal that fails a check is refused with
//! the reason, written for the model so it can fix it, and never reaches the tray.

use std::path::PathBuf;

use thiserror::Error;
use vivarium_core::{field, split};

use crate::store;
use crate::store::outcomes::FOLDER;
use crate::team::memory::entries::{self, AgentLayer};
use crate::team::memory::layers::Layers;
use crate::team::memory::settings::Caps;
use crate::team::memory::tray::{Stored, TrayKind, TrayOperation};
use crate::team::memory::{apply, clean};

/// The longest a skill's `SKILL.md` may be proposed, in characters.
const SKILL_CAP: usize = 20_000;
/// The longest the reason for an invalidation may be, in characters.
const REASON_CAP: usize = 500;
const TITLE_CAP: usize = 90;
/// The most proposals that wait for the author at once: a model cannot bury her tray, and no preference run
/// starts that could add none.
pub(crate) const TRAY_LIMIT: usize = 40;

/// Why a proposal was not kept.
#[derive(Debug, Error, PartialEq, Eq)]
pub(crate) enum Refusal {
    #[error(
        "identity and author belong to the space layer and work to the work layer; a memory may be in either"
    )]
    Layer,
    #[error("no work is open, so there is no work layer")]
    NoWork,
    #[error(
        "a name is lower-case letters, digits and hyphens, and a target is identity, author, work or memory/<name>"
    )]
    Target,
    #[error("the proposal has no words")]
    Empty,
    #[error("send only the words: Vivarium writes the file's header itself")]
    Front,
    #[error(
        "the text is longer than its limit of {0} characters: shorten it, or merge it with what is already kept, and propose again"
    )]
    TooLong(usize),
    #[error("that entry already exists: propose an update")]
    Exists,
    #[error("there is nothing there to update or to invalidate")]
    Missing,
    #[error("only a memory can be invalidated; the author alone deletes the rest")]
    NotAllowed,
    #[error(
        "a memory needs a one-line title of at most 90 characters and a type: agreement, preference, open-question, rejected or reference"
    )]
    Memory,
    #[error("a skill's SKILL.md starts with a header that has a description")]
    Skill,
    #[error(
        "the memory index would pass its limit of {0} characters: propose invalidating or merging memories first"
    )]
    IndexFull(usize),
    #[error("that part or root is not in this work")]
    Place,
    #[error("it says what is already there")]
    Unchanged,
    #[error("it is already waiting for the author")]
    Waiting,
    #[error("the file cannot be read as plain text")]
    Unreadable,
    #[error(
        "the author's tray already holds as many proposals as she can review at once: wait for her to decide them"
    )]
    Full,
}

impl Refusal {
    /// A proposal dropped for being redundant, which is no mistake of the model's.
    pub(crate) fn dropped(&self) -> bool {
        matches!(self, Self::Unchanged | Self::Waiting)
    }
}

/// Where a proposal's entry is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    Identity,
    Author,
    Work,
    Memory(String),
    Skill(String),
}

impl Target {
    pub(crate) fn parse(text: &str) -> Option<Self> {
        match text {
            "identity" => Some(Self::Identity),
            "author" => Some(Self::Author),
            "work" => Some(Self::Work),
            _ => text
                .strip_prefix("memory/")
                .filter(|slug| entries::valid_slug(slug))
                .map(|slug| Self::Memory(slug.to_owned()))
                .or_else(|| {
                    text.strip_prefix("skill/")
                        .filter(|name| entries::valid_slug(name))
                        .map(|name| Self::Skill(name.to_owned()))
                }),
        }
    }

    pub(crate) fn text(&self) -> String {
        match self {
            Self::Identity => "identity".to_owned(),
            Self::Author => "author".to_owned(),
            Self::Work => "work".to_owned(),
            Self::Memory(slug) => format!("memory/{slug}"),
            Self::Skill(name) => format!("skill/{name}"),
        }
    }

    /// The layer the entry can only be in, when there is only one.
    fn fixed_layer(&self) -> Option<AgentLayer> {
        match self {
            Self::Identity | Self::Author => Some(AgentLayer::Space),
            Self::Work => Some(AgentLayer::Work),
            Self::Memory(_) | Self::Skill(_) => None,
        }
    }

    /// The entry's file below its layer's folder.
    pub(crate) fn file(&self, layer: AgentLayer) -> PathBuf {
        let agent = PathBuf::from(FOLDER);
        match self {
            Self::Identity => agent.join("identity.md"),
            Self::Author => agent.join("author.md"),
            Self::Work => agent.join("work.md"),
            Self::Memory(slug) => entries::path_of(slug),
            Self::Skill(name) => apply::skill_folder(layer, name).join("SKILL.md"),
        }
    }
}

/// What a tool asked to be proposed.
pub(crate) struct New {
    pub(crate) layer: AgentLayer,
    pub(crate) target: Target,
    pub(crate) operation: TrayOperation,
    pub(crate) text: String,
    pub(crate) title: Option<String>,
    pub(crate) kind: Option<String>,
    /// The part a memory holds from and the hash its text has now.
    pub(crate) valid_from: Option<(String, String)>,
    pub(crate) root: Option<String>,
}

/// Where a proposal came from.
pub(crate) struct Provenance {
    pub(crate) id: String,
    pub(crate) source: String,
    pub(crate) from_archive: bool,
    pub(crate) by: String,
    pub(crate) at: String,
}

/// What a proposal is checked against.
pub(crate) struct Context<'a> {
    pub(crate) layers: &'a Layers,
    pub(crate) caps: &'a Caps,
    /// Proposals that already wait, in the tray and in this turn.
    pub(crate) waiting: &'a [Stored],
}

/// Whether two proposals ask for the same thing.
pub(crate) fn same(left: &Stored, right: &Stored) -> bool {
    left.target == right.target && left.operation == right.operation && left.text == right.text
}

/// How much of the entry's own words fit in it, in characters.
fn cap_of(target: &Target, operation: TrayOperation, caps: &Caps) -> usize {
    match (target, operation) {
        (Target::Memory(_), TrayOperation::Invalidate) => REASON_CAP,
        (Target::Memory(_), _) => caps.memory_index,
        (Target::Identity, _) => caps.identity,
        (Target::Author, _) => caps.author,
        (Target::Work, _) => caps.work,
        (Target::Skill(_), _) => SKILL_CAP,
    }
}

/// Whether `text` fits what the entry `target` can hold.
pub(crate) fn fits(
    target: &str,
    operation: TrayOperation,
    text: &str,
    caps: &Caps,
) -> Result<(), Refusal> {
    if text.trim().is_empty() {
        return Err(Refusal::Empty);
    }
    let parsed = Target::parse(target).ok_or(Refusal::Target)?;
    if matches!(parsed, Target::Memory(_)) && text.trim_start().starts_with("---") {
        return Err(Refusal::Front);
    }
    let cap = cap_of(&parsed, operation, caps);
    if text.chars().count() > cap {
        return Err(Refusal::TooLong(cap));
    }
    Ok(())
}

fn held_text(
    layers: &Layers,
    layer: AgentLayer,
    target: &Target,
) -> Result<Option<String>, Refusal> {
    layers.directory(layer).ok_or(Refusal::NoWork)?;
    layers
        .read(layer, &target.file(layer))
        .map_err(|_| Refusal::Unreadable)
}

/// What the operation comes to, given whether the entry is there.
fn settle(new: &New, held: Option<&str>) -> Result<TrayOperation, Refusal> {
    match (&new.target, new.operation, held) {
        (Target::Memory(_), TrayOperation::Add, Some(_)) => Err(Refusal::Exists),
        (Target::Memory(_), TrayOperation::Add, None) => Ok(TrayOperation::Add),
        (Target::Memory(_), operation, Some(file)) => live(file).map(|()| operation),
        (Target::Memory(_), _, None) => Err(Refusal::Missing),
        (_, TrayOperation::Invalidate, _) => Err(Refusal::NotAllowed),
        (_, _, None) => Ok(TrayOperation::Add),
        (_, _, Some(_)) => Ok(TrayOperation::Update),
    }
}

/// A memory that is already invalid has nothing left to change.
fn live(file: &str) -> Result<(), Refusal> {
    match field(split(file).front, "status").as_deref() {
        Some("invalid") => Err(Refusal::Missing),
        _ => Ok(()),
    }
}

/// What the entry says now, as the author reads it.
fn said(target: &Target, held: &str) -> String {
    match target {
        Target::Memory(_) => split(held).body.trim().to_owned(),
        _ => held.trim().to_owned(),
    }
}

fn one_line(title: &str) -> Option<String> {
    let title = clean::plain(title).trim().to_owned();
    (!title.is_empty() && !title.contains('\n') && title.chars().count() <= TITLE_CAP)
        .then_some(title)
}

/// A memory's title and type: those the proposal gives, or else the ones the memory already has. A new
/// memory must be given both.
fn described(new: &New, layers: &Layers, held: Option<&str>) -> Result<(String, String), Refusal> {
    let Target::Memory(slug) = &new.target else {
        return Ok((new.target.text(), new.target.text()));
    };
    let adding = new.operation == TrayOperation::Add;
    let title = match &new.title {
        Some(title) => one_line(title).ok_or(Refusal::Memory)?,
        None if adding => return Err(Refusal::Memory),
        None => known_title(layers, new.layer, slug, held),
    };
    let kind = match &new.kind {
        Some(kind) => entries::is_kind(kind)
            .then(|| kind.clone())
            .ok_or(Refusal::Memory)?,
        None if adding => return Err(Refusal::Memory),
        None => held
            .and_then(|file| field(split(file).front, "type"))
            .unwrap_or_else(|| "agreement".to_owned()),
    };
    Ok((title, kind))
}

/// What the index calls a memory, or else its first line, or else its name.
fn known_title(layers: &Layers, layer: AgentLayer, slug: &str, held: Option<&str>) -> String {
    let index = layers.text(layer, "memory.md").ok().flatten();
    index
        .as_deref()
        .and_then(|index| entries::titled(index, slug))
        .or_else(|| held.and_then(|file| entries::first_line(split(file).body)))
        .unwrap_or_else(|| slug.to_owned())
}

fn skill_ready(target: &Target, text: &str) -> Result<(), Refusal> {
    let described =
        field(split(text).front, "description").is_some_and(|text| !text.trim().is_empty());
    if matches!(target, Target::Skill(_)) && !described {
        return Err(Refusal::Skill);
    }
    Ok(())
}

fn index_fits(ctx: &Context<'_>, new: &New, title: &str) -> Result<(), Refusal> {
    let Target::Memory(slug) = &new.target else {
        return Ok(());
    };
    if new.operation == TrayOperation::Invalidate {
        return Ok(());
    }
    let index = ctx
        .layers
        .text(new.layer, "memory.md")
        .ok()
        .flatten()
        .unwrap_or_default();
    let next = apply::index_with(&index, slug, title, false);
    if next.chars().count() > ctx.caps.memory_index {
        return Err(Refusal::IndexFull(ctx.caps.memory_index));
    }
    Ok(())
}

fn placed(new: &New, layers: &Layers) -> Result<(), Refusal> {
    if new
        .target
        .fixed_layer()
        .is_some_and(|fixed| fixed != new.layer)
    {
        return Err(Refusal::Layer);
    }
    layers
        .directory(new.layer)
        .map(|_| ())
        .ok_or(Refusal::NoWork)
}

/// What a proposal came to once it passed its checks.
struct Checked {
    text: String,
    held: Option<String>,
    operation: TrayOperation,
    title: String,
    label: String,
}

fn checked(ctx: &Context<'_>, new: &New) -> Result<Checked, Refusal> {
    placed(new, ctx.layers)?;
    let text = clean::plain(&new.text).trim().to_owned();
    fits(&new.target.text(), new.operation, &text, ctx.caps)?;
    skill_ready(&new.target, &text)?;
    let held = held_text(ctx.layers, new.layer, &new.target)?;
    let operation = settle(new, held.as_deref())?;
    let (title, label) = described(new, ctx.layers, held.as_deref())?;
    index_fits(ctx, new, &title)?;
    let same_words = held
        .as_deref()
        .is_some_and(|held| said(&new.target, held) == text);
    if operation == TrayOperation::Update && same_words {
        return Err(Refusal::Unchanged);
    }
    Ok(Checked {
        text,
        held,
        operation,
        title,
        label,
    })
}

/// Checks a proposal and gives it its pin: the hash of the entry as it is now.
pub(crate) fn stage(ctx: &Context<'_>, new: New, origin: Provenance) -> Result<Stored, Refusal> {
    if ctx.waiting.len() >= TRAY_LIMIT {
        return Err(Refusal::Full);
    }
    let Checked {
        text,
        held,
        operation,
        title,
        label,
    } = checked(ctx, &new)?;
    let kind = if matches!(new.target, Target::Skill(_)) {
        TrayKind::Skill
    } else {
        TrayKind::Memory
    };
    let item = Stored {
        id: origin.id,
        kind,
        target: new.target.text(),
        operation,
        title,
        label,
        text,
        source: origin.source,
        by: origin.by,
        from_archive: origin.from_archive,
        created: origin.at,
        valid_from: new.valid_from.as_ref().map(|(path, _)| path.clone()),
        valid_from_hash: new.valid_from.map(|(_, hash)| hash),
        root: new.root,
        base: held.map(|text| store::hash(text.as_bytes())),
        offered: false,
        example: None,
    };
    if ctx.waiting.iter().any(|other| same(other, &item)) {
        return Err(Refusal::Waiting);
    }
    Ok(item)
}

/// A refusal for a place the proposal named that is not in the work.
pub(crate) fn elsewhere() -> Refusal {
    Refusal::Place
}

#[cfg(test)]
mod tests;
