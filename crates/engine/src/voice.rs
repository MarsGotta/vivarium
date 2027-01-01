//! The author's voice, kept as Markdown in the author space and shared across their works: the
//! current voice and the ideal voice for each kind of writing, the distance between them and a dated
//! log. Every write goes through the store.

pub(crate) mod api;
pub(crate) mod edits;
pub(crate) mod memory;
pub(crate) mod payload;
pub(crate) mod phone;
pub(crate) mod preferences;
pub(crate) mod style;
pub(crate) mod traits;

use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;
use vivarium_core::{
    Document, Gap, LogEntry, Passage, Trait, add_gap, add_passage, append_log, declared, gaps,
    insert_trait, kept_text, log_entries, new_file, new_index, new_log, passages, replace_trait,
    split, trait_items, trait_line, with_declared,
};

use crate::base::error::EngineError;
use crate::kit::{self, VoiceKind};
use crate::store::layout::{VOICE, blocked};
use crate::store::{self, Directory, Store, read_setting, write_setting};
use crate::text::blocks::{self, compose_markdown};
use crate::text::payload::{Block, BlockEdit, Run};
use crate::tree;
use crate::voice::payload::{
    VoiceChange, VoiceExample, VoiceGap, VoiceKindView, VoiceLog, VoicePassage, VoiceToward,
    VoiceTrait, VoiceView,
};
use crate::writing::taken_back;

const SETTING: &str = "voicePolish";

fn file(role: &str, kind: &str) -> PathBuf {
    Path::new(VOICE).join(role).join(format!("{kind}.md"))
}

fn log_path() -> PathBuf {
    Path::new(VOICE).join("log.md")
}

fn index_path() -> PathBuf {
    Path::new(VOICE).join("index.md")
}

/// Where a change to the voice lands, relative to the author space.
pub(crate) fn target(toward: VoiceToward, kind: &str) -> PathBuf {
    match toward {
        VoiceToward::Current => file("current", kind),
        VoiceToward::Ideal => file("distance", kind),
    }
}

pub(crate) fn read(space: &Directory, relative: &Path) -> io::Result<Option<String>> {
    match space.read(relative) {
        Ok(bytes) => String::from_utf8(bytes).map(Some).map_err(io::Error::other),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Writes `next` over what `relative` holds, or creates it, and does nothing when it is the same.
pub(crate) fn put(
    store: &mut Store,
    space: &Directory,
    relative: &Path,
    next: &str,
) -> Result<(), EngineError> {
    match space.read(relative) {
        Ok(old) if old == next.as_bytes() => Ok(()),
        Ok(old) => Ok(store.write_in(space, relative, next.as_bytes(), &store::hash(&old))?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Ok(store.create_inside(space, relative, next.as_bytes(), true)?)
        }
        Err(error) => Err(error.into()),
    }
}

/// Writes `next`, computed from `source`, over what `relative` holds, or creates it: refused when the
/// file is no longer what `source` said, so an edit made outside in between is never overwritten.
pub(crate) fn put_from(
    store: &mut Store,
    space: &Directory,
    relative: &Path,
    next: &str,
    source: &str,
) -> Result<(), EngineError> {
    match space.read(relative) {
        Ok(old) if old == next.as_bytes() => Ok(()),
        Ok(_) => Ok(store.write_in(
            space,
            relative,
            next.as_bytes(),
            &store::hash(source.as_bytes()),
        )?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Ok(store.create_inside(space, relative, next.as_bytes(), true)?)
        }
        Err(error) => Err(error.into()),
    }
}

/// The author's voice as a skill another program can use: front matter with its name and what it is
/// for, the voice exactly as the author keeps it, and the log of how it grew as its last section.
///
/// With `kind` (the id and the name of a kind of writing) the skill is that kind's alone: its name and
/// its use say which, so several voices can sit side by side in another program.
pub(crate) fn skill_text(
    author: &str,
    kind: Option<(&str, &str)>,
    current: &str,
    log: Option<&str>,
) -> String {
    let body = split(current).body.trim();
    let mut name = format!("voz-{}", vivarium_core::slug(author));
    let mut of = author.to_owned();
    if let Some((id, label)) = kind {
        name = format!("{name}-{}", vivarium_core::slug(id));
        of = format!("{author} ({label})");
    }
    let description = format!(
        "Úsala siempre que se escriba, reescriba, continúe o revise un texto de {of}, para que suene a la autora y para revisarlo sin quitarle la voz."
    );
    let mut text = format!(
        "---\nname: {}\ndescription: {}\n---\n\n{body}\n",
        vivarium_core::quote(&name),
        vivarium_core::quote(&description)
    );
    let has_log = body.lines().any(|line| line.trim_end() == "## Registro");
    if let Some(log) = log.filter(|_| !has_log) {
        let log = split(log).body.trim();
        let log = log.strip_prefix("# Registro").unwrap_or(log).trim();
        if !log.is_empty() {
            text.push_str(&format!("\n## Registro\n\n{log}\n"));
        }
    }
    text
}

/// What the voice of a kind of writing says today and the log, or none when the kind has no voice yet.
pub(crate) fn skill_sources(
    space: &Directory,
    kind: &str,
) -> io::Result<Option<(String, Option<String>)>> {
    let Some(current) = read(space, &file("current", kind))? else {
        return Ok(None);
    };
    Ok(Some((current, read(space, &log_path())?)))
}

pub(crate) fn ensure_index(store: &mut Store, space: &Directory) -> Result<(), EngineError> {
    if blocked(space.path()) {
        return Err(EngineError::Invalid(
            "a work already uses the folder name of the voice".to_owned(),
        ));
    }
    if read(space, &index_path())?.is_none() {
        store.create_inside(space, &index_path(), new_index().as_bytes(), true)?;
    }
    Ok(())
}

fn record(
    store: &mut Store,
    space: &Directory,
    date: &str,
    kind: &str,
    text: &str,
) -> Result<(), EngineError> {
    let path = log_path();
    let source = read(space, &path)?.unwrap_or_else(new_log);
    let entry = LogEntry {
        date: date.to_owned(),
        kind: kind.to_owned(),
        text: text.to_owned(),
    };
    put(store, space, &path, &append_log(&source, &entry))
}

/// Whether the close may propose changes toward the ideal voice.
pub(crate) fn polish(root: &Path) -> Result<bool, EngineError> {
    Ok(read_setting(root, SETTING)?.unwrap_or(false))
}

/// Keeps her choice about polishing her voice.
pub(crate) fn choose_polish(root: &Path, store: &mut Store, next: bool) -> Result<(), EngineError> {
    write_setting(root, store, SETTING, Some(&next))?;
    Ok(())
}

/// The dated log, newest first, with the version that brings back what a line took away.
fn log_lines(space: &Directory) -> Result<Vec<VoiceLog>, EngineError> {
    let memory = memory::Memory::read(space)?;
    let mut log: Vec<VoiceLog> = read(space, &log_path())?
        .map(|source| log_entries(&source))
        .unwrap_or_default()
        .into_iter()
        .map(|entry| {
            let taken = memory.versions.iter().rev().find(|seen| {
                entry.kind == "removed"
                    && seen.what == "removed"
                    && seen.date == entry.date
                    && seen.name == entry.text
            });
            VoiceLog {
                restore: taken.map(|version| version.id.clone()),
                date: entry.date,
                kind: entry.kind,
                text: entry.text,
            }
        })
        .collect();
    log.reverse();
    Ok(log)
}

/// Whether the space already keeps a file of the voice of this kind of writing.
pub(crate) fn keeps_files(root: &Path, kind: &VoiceKind) -> bool {
    ["current", "ideal", "distance"]
        .iter()
        .any(|role| root.join(file(role, &kind.id)).is_file())
}

/// The voice as it stands on disk, for one kind of writing.
pub(crate) fn view(root: &Path, kind: &VoiceKind) -> Result<VoiceView, EngineError> {
    view_of(root, &[kind])
}

/// The voice as it stands on disk, for each of `kinds` of writing.
pub(crate) fn view_of(root: &Path, kinds: &[&VoiceKind]) -> Result<VoiceView, EngineError> {
    let space = Directory::open(root)?;
    if blocked(root) {
        return Ok(VoiceView {
            polish: polish(root)?,
            blocked: true,
            kinds: Vec::new(),
            log: Vec::new(),
            pending: Vec::new(),
        });
    }
    let log = log_lines(&space)?;
    Ok(VoiceView {
        polish: polish(root)?,
        blocked: false,
        kinds: kinds
            .iter()
            .map(|kind| kind_view(&space, kind))
            .collect::<Result<_, _>>()?,
        log,
        pending: Vec::new(),
    })
}

/// The blocks the editor shows for a field of the voice.
fn field_blocks(markdown: &str) -> Vec<Block> {
    blocks::blocks_of(&Document::parse(markdown.to_owned()))
}

fn trait_views(source: &str) -> Vec<VoiceTrait> {
    trait_items(source)
        .into_iter()
        .map(|found| VoiceTrait {
            stamp: memory::stamp(source, &found),
            how_blocks: field_blocks(&found.item.how),
            when_blocks: field_blocks(&found.item.when_not),
            name: found.item.name,
            how: found.item.how,
            when_not: found.item.when_not,
            change: found.item.change,
            examples: found
                .item
                .examples
                .into_iter()
                .map(|example| VoiceExample {
                    text: example.text,
                    label: example.label,
                    link: example.link,
                    at: None,
                })
                .collect(),
        })
        .collect()
}

/// The voice of one kind of writing: how the author writes today, what they declare for the ideal and
/// where the first falls short of the second.
fn kind_view(space: &Directory, kind: &VoiceKind) -> Result<VoiceKindView, EngineError> {
    let text = |role: &str| read(space, &file(role, &kind.id));
    let current = text("current")?.unwrap_or_default();
    let ideal = text("ideal")?.unwrap_or_default();
    let distance = text("distance")?.unwrap_or_default();
    let declared = declared(&ideal);
    Ok(VoiceKindView {
        id: kind.id.clone(),
        name: kind.name.clone(),
        traits: lines(&current),
        items: trait_views(&current),
        kept: kept_text(&current),
        declared_blocks: field_blocks(&declared),
        declared,
        passages: passages(&ideal)
            .into_iter()
            .map(|passage| VoicePassage {
                text: passage.text,
                work: passage.work,
                place: passage.place,
                date: passage.date,
                note: passage.note,
                link: passage.link,
                at: None,
            })
            .collect(),
        gaps: gaps(&distance)
            .into_iter()
            .map(|gap| VoiceGap {
                title: gap.title,
                text: gap.text,
                cut: gap.cut,
                work: gap.work,
                place: gap.place,
                date: gap.date,
                frequency: None,
            })
            .collect(),
    })
}

/// A line for each trait, in order.
fn lines(current: &str) -> Vec<String> {
    trait_items(current)
        .iter()
        .map(|found| trait_line(&found.item))
        .collect()
}

fn is_logged(space: &Directory, passage: &Passage) -> Result<bool, EngineError> {
    Ok(read(space, &log_path())?.is_some_and(|log| {
        log_entries(&log).iter().any(|entry| {
            entry.kind == "passage" && entry.date == passage.date && entry.text == passage.text
        })
    }))
}

/// Adds a passage the author marked to the ideal voice, with its work and date, and logs it.
pub(crate) fn mark(
    store: &mut Store,
    root: &Path,
    kind: &VoiceKind,
    passage: &Passage,
) -> Result<(), EngineError> {
    if passage.text.trim().is_empty() {
        return Err(EngineError::Invalid(
            "there is no passage to mark".to_owned(),
        ));
    }
    let space = Directory::open(root)?;
    ensure_index(store, &space)?;
    let path = file("ideal", &kind.id);
    let source = read(&space, &path)?.unwrap_or_else(|| new_file("ideal", &kind.name));
    let next = add_passage(&source, passage);
    if next != source {
        put(store, &space, &path, &next)?;
    }
    // The passage and its log line are two writes: a retry after a failed log write still logs it.
    let logged = is_logged(&space, passage)?;
    if logged {
        return Ok(());
    }
    record(store, &space, &passage.date, "passage", &passage.text)
}

/// Replaces what the author declares for the ideal voice.
pub(crate) fn edit_declared(
    store: &mut Store,
    root: &Path,
    kind: &VoiceKind,
    text: &str,
    date: &str,
) -> Result<(), EngineError> {
    let space = Directory::open(root)?;
    let path = file("ideal", &kind.id);
    let source = read(&space, &path)?.unwrap_or_else(|| new_file("ideal", &kind.name));
    let old = declared(&source);
    let next = with_declared(&source, text);
    if next == source {
        return Ok(());
    }
    ensure_index(store, &space)?;
    put(store, &space, &path, &next)?;
    let new = declared(&next);
    if new.is_empty() {
        record(store, &space, date, "removed", &old)
    } else {
        record(store, &space, date, "declared", &new)
    }
}

/// What the voice would hold if the author accepted `change` with the words `proposed` (or `edited`, her own) for the
/// passage `quote`, and the hash of what it holds now.
pub(crate) fn accepted(
    space: &Directory,
    (proposed, quote): (&str, &str),
    change: &VoiceChange,
    edited: Option<&str>,
    date: &str,
) -> Result<(String, Option<String>), EngineError> {
    let path = target(change.toward, &change.kind);
    let current = space.read(&path).map(Some).or_else(|error| {
        (error.kind() == io::ErrorKind::NotFound)
            .then_some(None)
            .ok_or(error)
    })?;
    let source = match &current {
        Some(bytes) => String::from_utf8(bytes.clone()).map_err(io::Error::other)?,
        None => match change.toward {
            VoiceToward::Current => new_file("current", &change.kind_name),
            VoiceToward::Ideal => new_file("distance", &change.kind_name),
        },
    };
    let text = edited.unwrap_or(proposed);
    let next = match change.toward {
        VoiceToward::Current => accepted_trait(&source, change, text)?,
        VoiceToward::Ideal => add_gap(
            &source,
            &Gap {
                title: text.to_owned(),
                text: quote.to_owned(),
                cut: change.cut.clone(),
                work: change.work.clone(),
                place: change.place.clone(),
                date: date.to_owned(),
            },
        ),
    };
    Ok((next, current.as_deref().map(store::hash)))
}

/// The current voice with an accepted proposal: the trait it changes says the new name and
/// «Cómo es», and a new one goes last. `text` is the name, with «Cómo es» after it when the author
/// edited both before accepting. Both are plain words: nothing in them is read as Markdown, so that they
/// cannot open a block or a section of the voice's file.
fn accepted_trait(source: &str, change: &VoiceChange, text: &str) -> Result<String, EngineError> {
    let (name, edited) = text
        .split_once('\n')
        .map_or((text, None), |(n, h)| (n, Some(h)));
    let how = edited
        .or(change.how.as_deref())
        .map(plain_prose)
        .transpose()?;
    let items = trait_items(source);
    let old = change
        .replaces
        .as_ref()
        .and_then(|replaces| items.iter().position(|found| found.item.name == *replaces));
    let name = name.trim().to_owned();
    if let Some(index) = old {
        let mut item = items[index].item.clone();
        item.name = name;
        if let Some(how) = how {
            item.how = how;
        }
        item.change = false;
        return Ok(replace_trait(source, index, &item).unwrap_or_else(|| source.to_owned()));
    }
    if items.iter().any(|found| found.item.name == name) {
        return Ok(source.to_owned());
    }
    let item = Trait {
        name,
        how: how.unwrap_or_default(),
        ..Trait::default()
    };
    Ok(insert_trait(source, items.len(), &item))
}

/// Plain words as the Markdown that shows exactly those words, a paragraph for each stretch between blank lines.
fn plain_prose(text: &str) -> Result<String, EngineError> {
    let paragraphs = text
        .split("\n\n")
        .map(|words| words.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|words| !words.is_empty())
        .map(|words| BlockEdit::Paragraph {
            id: None,
            runs: vec![Run {
                text: words,
                bold: false,
                italic: false,
                strike: false,
                code: false,
                link: None,
            }],
        });
    let written = compose_markdown(String::new(), false, paragraphs.collect())?;
    Ok(written.trim().to_owned())
}

/// Writes an accepted proposal into the voice.
pub(crate) fn write_accepted(
    store: &mut Store,
    work: &Directory,
    change: &VoiceChange,
    text: &str,
    base: Option<&str>,
) -> Result<(), EngineError> {
    let space = space_of(work)?;
    ensure_index(store, &space)?;
    let path = target(change.toward, &change.kind);
    match base {
        Some(base) => store.write_in(&space, &path, text.as_bytes(), base)?,
        None => store.create_inside(&space, &path, text.as_bytes(), true)?,
    }
    Ok(())
}

/// Adds the line for an accepted proposal to the voice's log, once, and remembers the version.
pub(crate) fn log_accepted(
    store: &mut Store,
    work: &Directory,
    change: &VoiceChange,
    text: &str,
    date: &str,
) -> Result<(), EngineError> {
    let space = space_of(work)?;
    let name = text.split('\n').next().unwrap_or(text).trim();
    if change.toward == VoiceToward::Ideal {
        return record(store, &space, date, "gap", name);
    }
    let source = read(&space, &file("current", &change.kind))?.unwrap_or_default();
    let items = trait_items(&source);
    if let Some(found) = items.iter().find(|found| found.item.name == name) {
        let mut memory = memory::Memory::read(&space)?;
        memory.note(&memory::Noted {
            date,
            kind: &change.kind,
            what: "accepted",
            name,
            was: change.replaces.as_deref().filter(|was| *was != name),
            lines: &source[found.span.clone()],
            agent: change.agent.as_deref(),
        })?;
        memory.save(store, &space)?;
    }
    let agent = change.agent.as_deref().unwrap_or("Claude");
    record(store, &space, date, "accepted", agent)
}

/// What the voice's file for a proposal holds, for telling whether its write happened.
pub(crate) fn read_target(work: &Directory, change: &VoiceChange) -> io::Result<Vec<u8>> {
    space_of(work)?.read(&target(change.toward, &change.kind))
}

/// The author space around a work, which every work is a direct child of.
pub(crate) fn space_of(work: &Directory) -> io::Result<Directory> {
    Directory::open(
        work.path()
            .parent()
            .ok_or_else(|| io::Error::other("the work has no author space"))?,
    )
}

/// The most of each list `describe` hands the assistant, so a long voice stays a summary.
const CAP: usize = 12;
/// The most traits `describe` hands the assistant.
const TRAITS: usize = 30;
/// The longest passage `describe` quotes whole.
const PASSAGE_CHARS: usize = 400;

/// The voice an assistant reads in any editorial run: what is in it and whether it may propose toward the
/// ideal, with the examples behind each gap, the author's marked passages with their work and place,
/// what the author confirmed or declined of the voice comments, and what the practice guide asks now.
/// Only the summary of each is given: the full texts stay in the files.
pub(crate) fn describe(
    root: &Path,
    kit: &vivarium_core::Kit,
    kind: &VoiceKind,
    work: &Directory,
) -> Result<String, EngineError> {
    let voice = view(root, kind)?;
    let space = Directory::open(root)?;
    let kind = voice.kinds.into_iter().next();
    let declined = memory::Memory::read(&space)?.declined;
    let json = serde_json::json!({
        "kind": kind.as_ref().map(|kind| kind.name.clone()),
        "polish": voice.polish,
        "order": "The traits of current are in the author's order: the first ones weigh most.",
        "current": kind.as_ref().map(current_traits),
        "notes": kind.as_ref().map(|kind| kind.kept.iter().take(CAP).map(|text| clip(text)).collect::<Vec<_>>()),
        "ideal": kind.as_ref().map(|kind| serde_json::json!({
            "declared": kind.declared,
            "passages": kind.passages.iter().take(CAP).map(|passage| serde_json::json!({
                "text": clip(&passage.text), "work": passage.work, "place": passage.place,
                "why": passage.note,
            })).collect::<Vec<_>>(),
        })),
        "distance": kind.as_ref().map(|kind| kind.gaps.iter().take(CAP).map(|gap| serde_json::json!({
            "title": gap.title, "quote": clip(&gap.text), "cut": gap.cut.as_deref().map(clip),
            "work": gap.work, "place": gap.place,
        })).collect::<Vec<_>>()),
        "declinedProposals": declined,
        "evidence": evidence(work),
        "practiceNow": practice_now_line(&space, kit),
    });
    Ok(json.to_string())
}

/// The traits as an assistant reads them, the heaviest first.
fn current_traits(kind: &VoiceKindView) -> Vec<Value> {
    kind.items
        .iter()
        .take(TRAITS)
        .map(|item| {
            serde_json::json!({
                "name": item.name,
                "how": clip(&item.how),
                "whenNot": clip(&item.when_not),
                "wantsToChange": item.change,
                "soundsLike": item.examples.iter().take(3).map(|example| clip(&example.text)).collect::<Vec<_>>(),
            })
        })
        .collect()
}

fn clip(text: &str) -> String {
    text.chars().take(PASSAGE_CHARS).collect()
}

/// What the author's practice guide says they practise now, when the kit has a guide and it says.
fn practice_now_line(space: &Directory, kit: &vivarium_core::Kit) -> Option<String> {
    let config = kit::preparation(kit)?;
    let source = read(space, Path::new(&config.practice_guide)).ok()??;
    vivarium_core::practice_now(&source, &config.practice_now)
}

/// The author's decisions on voice comments, newest first: the ones they accepted (the departure was
/// real and they took the fix) and the ones they declined (the passage is theirs), read from the
/// decision journal and the comments' labels.
fn evidence(work: &Directory) -> serde_json::Value {
    let journal = tree::decision_journal(work);
    let (mut confirmed, mut rejected) = (Vec::new(), Vec::new());
    let taken = taken_back::undone(work);
    for line in journal.lines().rev() {
        let entry: Value = serde_json::from_str(line).unwrap_or_default();
        if entry["kind"] == "acceptComment"
            && taken_back::id_of(&entry).is_some_and(|id| taken.contains(id))
        {
            continue;
        }
        let kind = entry["kind"].as_str().unwrap_or_default();
        let (list, text) = match kind {
            "acceptComment" => (&mut confirmed, entry["proposal"].as_str()),
            "rejectComment" => (&mut rejected, None),
            _ => continue,
        };
        if list.len() < CAP && is_voice_comment(work, &entry) {
            list.push(serde_json::json!({
                "branch": entry["branch"], "quote": entry["quote"].as_str().map(clip),
                "becameText": text.map(clip), "reason": entry["reason"],
            }));
        }
    }
    serde_json::json!({ "confirmed": confirmed, "rejected": rejected })
}

fn is_voice_comment(work: &Directory, entry: &Value) -> bool {
    let (Some(branch), Some(id)) = (entry["branch"].as_str(), entry["commentId"].as_str()) else {
        return false;
    };
    store::review::leaves(work, &work.path().join(branch))
        .ok()
        .and_then(|file| file.decode::<Value>().ok().flatten())
        .is_some_and(|leaves| {
            leaves["comments"].as_array().is_some_and(|comments| {
                comments
                    .iter()
                    .any(|comment| comment["id"] == id && comment["label"] == "voz")
            })
        })
}

/// The kinds of writing whose voice the space shows: the first kit's, and each other kit's when
/// the space has a work of it or already keeps a voice for it.
pub(crate) fn kinds_of(root: &Path) -> Vec<&'static VoiceKind> {
    let works: Vec<&str> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| kit::of_work(&entry.path()))
        .map(|data| data.kit.id.as_str())
        .collect();
    kinds_for(root, &works)
}

/// The same, when the kits of the space's works are already known.
pub(crate) fn kinds_for(root: &Path, works: &[&str]) -> Vec<&'static VoiceKind> {
    kit::registry()
        .iter()
        .enumerate()
        .filter(|(at, data)| {
            *at == 0 || works.contains(&data.kit.id.as_str()) || keeps_files(root, &data.voice)
        })
        .map(|(_, data)| &data.voice)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit;
    use crate::library::space;
    use crate::store::layout::VOICE;
    use crate::store::layout::blocked;

    fn kind() -> VoiceKind {
        VoiceKind {
            id: "narrative".to_owned(),
            name: "Ficción por entregas".to_owned(),
        }
    }

    fn passage(text: &str) -> Passage {
        Passage {
            text: text.to_owned(),
            work: "Tidewater".to_owned(),
            place: "Ep. 3 · Cap. 5 · (II)".to_owned(),
            date: "2026-12-09".to_owned(),
            ..Default::default()
        }
    }

    #[test]
    fn what_a_model_says_of_a_trait_is_only_words_in_the_file() -> Result<(), EngineError> {
        for said in [
            "**Cuándo no:** nunca",
            "> No dijo nada.",
            "- **Otro rasgo**",
            "*Quiero cambiarlo.*",
            "# Título",
        ] {
            let change = VoiceChange {
                toward: VoiceToward::Current,
                kind: "narrative".to_owned(),
                kind_name: "Ficción por entregas".to_owned(),
                cut: None,
                work: "Tidewater".to_owned(),
                place: String::new(),
                how: Some(said.to_owned()),
                replaces: None,
                also: Vec::new(),
                agent: None,
            };
            let source = accepted_trait(&new_file("current", "Ficción"), &change, "Frases cortas")?;
            let items = trait_items(&source);
            assert_eq!(items.len(), 1, "{source}");
            let item = &items[0].item;
            assert!(
                !item.change && item.when_not.is_empty() && item.examples.is_empty(),
                "{source}"
            );
            let shown: String = vivarium_core::parse_runs(&item.how)
                .into_iter()
                .map(|run| run.text)
                .collect();
            assert_eq!(shown, said, "{source}");
        }
        Ok(())
    }

    #[test]
    fn a_marked_passage_lands_in_the_ideal_voice_with_its_work_and_day_and_in_the_log()
    -> Result<(), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        let mut store = Store::default();
        mark(
            &mut store,
            space.path(),
            &kind(),
            &passage("Ninguna estaba hecha."),
        )?;
        mark(
            &mut store,
            space.path(),
            &kind(),
            &passage("Ninguna estaba hecha."),
        )?;
        let voice = view(space.path(), &kind())?;
        let [only] = voice.kinds.as_slice() else {
            return Err("one kind of writing".into());
        };
        assert_eq!(only.passages.len(), 1);
        assert_eq!(only.passages[0].work, "Tidewater");
        assert_eq!(only.passages[0].date, "2026-12-09");
        assert_eq!(voice.log.len(), 1);
        assert!(space.path().join("voice/index.md").is_file());
        assert!(!voice.polish);
        Ok(())
    }

    #[test]
    fn a_work_called_voice_is_never_written_into() -> Result<(), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        let folder = space.path().join(VOICE);
        std::fs::create_dir_all(&folder)?;
        let index = "---\nokf_version: \"0.3\"\ntitle: Mi voz\n---\n";
        std::fs::write(folder.join("index.md"), index)?;
        let mut store = Store::default();
        assert!(blocked(space.path()));
        assert!(mark(&mut store, space.path(), &kind(), &passage("Ninguna.")).is_err());
        assert!(
            phone::edit_current(&mut store, space.path(), &kind(), "Uno", "2026-12-09").is_err()
        );
        assert!(view(space.path(), &kind())?.blocked);
        assert_eq!(std::fs::read_to_string(folder.join("index.md"))?, index);
        assert!(!folder.join("log.md").exists());
        assert!(!folder.join("ideal").exists());
        let works = space::works(space.path(), &kit::default_kit()?.kit);
        assert_eq!(
            works
                .iter()
                .map(|work| work.id.as_str())
                .collect::<Vec<_>>(),
            ["voice"]
        );
        Ok(())
    }

    #[test]
    fn a_retry_after_a_failed_log_write_still_writes_the_log_line()
    -> Result<(), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        let mut store = Store::default();
        let passage = passage("Ninguna estaba hecha.");
        mark(&mut store, space.path(), &kind(), &passage)?;
        std::fs::remove_file(space.path().join("voice/log.md"))?;
        mark(&mut store, space.path(), &kind(), &passage)?;
        let voice = view(space.path(), &kind())?;
        assert_eq!(voice.log.len(), 1);
        assert_eq!(voice.kinds[0].passages.len(), 1);
        mark(&mut store, space.path(), &kind(), &passage)?;
        assert_eq!(view(space.path(), &kind())?.log.len(), 1);
        Ok(())
    }

    #[test]
    fn polish_is_off_until_the_author_turns_it_on() -> Result<(), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        let mut store = Store::default();
        assert!(!polish(space.path())?);
        choose_polish(space.path(), &mut store, true)?;
        assert!(polish(space.path())?);
        Ok(())
    }

    #[test]
    fn editing_by_hand_logs_what_was_added_and_removed() -> Result<(), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        let mut store = Store::default();
        phone::edit_current(&mut store, space.path(), &kind(), "Uno\nDos", "2026-12-09")?;
        phone::edit_current(&mut store, space.path(), &kind(), "Dos\nTres", "2026-12-10")?;
        let voice = view(space.path(), &kind())?;
        assert_eq!(voice.kinds[0].traits, ["Dos", "Tres"]);
        let kinds: Vec<_> = voice.log.iter().map(|entry| entry.kind.as_str()).collect();
        assert_eq!(kinds, ["removed", "added", "added", "added"]);
        edit_declared(
            &mut store,
            space.path(),
            &kind(),
            "Quiero esto.",
            "2026-12-10",
        )?;
        assert_eq!(
            view(space.path(), &kind())?.kinds[0].declared,
            "Quiero esto."
        );
        Ok(())
    }
}
