//! Where the author goes on: the text she was writing, or the next one to write.

use std::path::{Path, PathBuf};

use vivarium_core::Kit;

use crate::store;
use crate::tree::{Node, resolve};

/// Where the work goes on, with when: where the author is writing. That is the draft she touched last, a text
/// that is written and neither approved, scheduled nor published; with no draft, the first text after the last
/// she finished that is not finished, then the first one left behind. A finished one is the answer only when
/// nothing is left to write.
///
/// In a work a bring-in wrote, the files' times say nothing: the bring-in writes them one after
/// another. There a draft was touched by the author's own last version (a version a bring-in made
/// does not count), or written in since the bring-in was versioned and not yet in a version of its
/// own. Elsewhere it is the file that changed last. When nothing says, or several drafts share the
/// latest moment, it is the next one in reading order. None when the work has no branch.
pub(crate) fn last_changed(work: &Path, nodes: &[Node], kit: &Kit) -> Option<(usize, u32)> {
    let resumable = resumable(nodes, kit);
    let files = stamped(work, nodes, &resumable);
    let drafts: Vec<_> = files
        .iter()
        .filter(|(at, ..)| !nodes[*at].blank && !nodes[*at].done())
        .cloned()
        .collect();
    if drafts.is_empty() {
        let next = after_published(nodes, kit)?;
        let when = files.iter().find(|(at, ..)| *at == next);
        return Some((next, when.map_or(0, |(.., stamp)| stamp.seconds())));
    }
    let brought = brought_in(work);
    let said = match &brought {
        Some((history, folder)) => last_written(history, folder, nodes, &drafts),
        // Files that share the newest moment say nothing, whatever they hold.
        None => latest_file(&files).and_then(|_| latest_file(&drafts)),
    };
    // A bring-in wrote every file at once: with nothing written since, the next one to publish is the answer.
    said.or_else(|| {
        if brought.is_some() {
            let next = after_published(nodes, kit)?;
            let when = files.iter().find(|(at, ..)| *at == next);
            return Some((next, when.map_or(0, |(.., stamp)| stamp.seconds())));
        }
        // Several share the latest moment: the first draft after what is already out, else the first one.
        let out = nodes.iter().rposition(Node::published);
        let next = drafts
            .iter()
            .find(|(at, ..)| out.is_none_or(|last| *at > last))
            .or(drafts.first())?;
        Some((next.0, next.2.seconds()))
    })
}

type Stamped = (usize, PathBuf, store::Stamp);

fn stamped(work: &Path, nodes: &[Node], wanted: &[bool]) -> Vec<Stamped> {
    nodes
        .iter()
        .enumerate()
        .filter(|(at, _)| wanted[*at])
        .filter_map(|(at, node)| {
            let file = resolve(work, &node.id)?;
            let stamp = store::Stamp::of(&file).ok()?;
            Some((at, file, stamp))
        })
        .collect()
}

/// What a bring-in left of this work's history, with its folder, when one wrote it.
fn brought_in(work: &Path) -> Option<(store::Authorship, &str)> {
    let folder = work.file_name()?.to_str()?;
    let history = store::authorship(work.parent()?, folder)?;
    history.brought_in?;
    Some((history, folder))
}

/// The one of these the author's own last version wrote in, or one written since and not yet in a version.
fn last_written(
    history: &store::Authorship,
    folder: &str,
    nodes: &[Node],
    files: &[Stamped],
) -> Option<(usize, u32)> {
    let texts: Vec<store::Text> = files
        .iter()
        .map(|(at, file, stamp)| store::Text {
            path: format!("{folder}/{}", nodes[*at].id),
            file: file.clone(),
            changed: stamp.seconds(),
        })
        .collect();
    let written = history.last_written(&texts);
    written.map(|(text, when)| (files[text].0, when))
}

/// The branches the thread can be picked up at: the texts that are not firm yet, whatever their type; when every
/// one is published, those of a publishable type; and, when the work publishes nothing, any text.
fn resumable(nodes: &[Node], kit: &Kit) -> Vec<bool> {
    let tiers: [fn(&Node, &Kit) -> bool; 3] = [
        |node, kit| kit.is_publishable(&node.level.id) && !node.firm,
        |node, kit| kit.is_publishable(&node.level.id),
        |_, _| true,
    ];
    tiers
        .iter()
        .map(|belongs| {
            nodes
                .iter()
                .map(|node| node.dir.is_none() && belongs(node, kit))
                .collect::<Vec<_>>()
        })
        .find(|mask| mask.iter().any(|&on| on))
        .unwrap_or_else(|| vec![false; nodes.len()])
}

/// The part whose file changed last, when one did so alone: files that share the latest moment say
/// nothing.
fn latest_file(files: &[(usize, PathBuf, store::Stamp)]) -> Option<(usize, u32)> {
    let latest = files.iter().map(|(.., stamp)| stamp.modified()).max()?;
    let mut tied = files
        .iter()
        .filter(|(.., stamp)| stamp.modified() == latest);
    let (at, _, stamp) = tied.next()?;
    tied.next().is_none().then_some((*at, stamp.seconds()))
}

/// The next unit to write, in reading order: the first one after the last that is done that is not done; else
/// the first one that was left behind; and the last unit when every one is done.
///
/// What counts as a unit goes by the type's flag and never by depth: the nodes of a publishable type,
/// numbered or not, and when the work publishes nothing, its text leaves.
fn after_published(nodes: &[Node], kit: &Kit) -> Option<usize> {
    let publishes = nodes.iter().any(|node| kit.is_publishable(&node.level.id));
    let units: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| {
            if publishes {
                kit.is_publishable(&node.level.id)
            } else {
                node.dir.is_none()
            }
        })
        .map(|(at, _)| at)
        .collect();
    let next = units
        .iter()
        .rposition(|&at| nodes[at].done())
        .map_or(0, |last| last + 1);
    units[next..]
        .iter()
        .find(|&&at| !nodes[at].done())
        .or_else(|| units.iter().find(|&&at| !nodes[at].done()))
        .or(units.last())
        .copied()
}
