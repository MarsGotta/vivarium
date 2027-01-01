//! What publishing a part, or approving it where that settles it, does to what was added from it: the footnotes stop saying «draft», and a
//! root born from it stops being one.

use std::path::{Path, PathBuf};

use vivarium_core::{Document, Fact, RootHeader, facts, split, without_note_word};

use crate::base::trouble_log::Heeded;
use crate::kit::AdditionsConfig;
use crate::roots::{RootSource, linked_now, root_sources};
use crate::store::undo::Written;
use crate::store::{self, Directory, Store};
use crate::tree::Locations;

/// The part a sheet is asked about, with the moves that say where the parts its links name are now.
pub(crate) struct Named<'a> {
    pub(crate) branch: &'a str,
    pub(crate) moves: &'a Locations,
}

impl Named<'_> {
    /// Whether the link `href` of the sheet `root` names it.
    pub(crate) fn by(&self, root: &str, href: &str) -> bool {
        linked_now(self.moves, root, href).is_some_and(|path| path == self.branch)
    }
}

/// The footnoted facts of `root` that come from the part and still say they are drafts.
pub(crate) fn draft_facts(
    root: &RootSource,
    part: &Named<'_>,
    config: &AdditionsConfig,
) -> Vec<Fact> {
    let said = format!(", {}", config.draft_note);
    facts(&root.source)
        .into_iter()
        .filter(|fact| {
            !config.draft_note.is_empty()
                && fact.tail.contains(&said)
                && fact
                    .link
                    .as_ref()
                    .is_some_and(|(_, href)| part.by(&root.id, href))
        })
        .collect()
}

/// The header of a draft root that names the part among its sources, turned firm.
fn born_here(root: &str, file: &str, part: &Named<'_>) -> Option<String> {
    let front = split(file).front;
    let header = RootHeader::read(front)?;
    let named = header
        .records("sources", &["resource".to_owned()])
        .into_iter()
        .filter_map(|cells| cells.first().copied().flatten())
        .any(|href| part.by(root, href));
    let front = named.then(|| header.firmed()).flatten()?;
    Some(
        Document::parse(file.to_owned())
            .with_front(&front)
            .source()
            .to_owned(),
    )
}

/// The root's text once the part is published, or none when nothing in it changes.
fn firmed(root: &RootSource, part: &Named<'_>, config: &AdditionsConfig) -> Option<String> {
    let words = (!config.draft_note.is_empty()).then(|| {
        without_note_word(&root.source, &config.draft_note, |href| {
            part.by(&root.id, href)
        })
    })?;
    let file = words.as_deref().unwrap_or(&root.source);
    born_here(&root.id, file, part).or(words)
}

/// Turns firm what came from a branch that is now settled, and says which roots it wrote over. A root
/// that another program changed meanwhile is left as it is: the state of its facts is read from the
/// part either way.
pub(crate) fn firm(
    store: &mut Store,
    work: &Directory,
    branch: &str,
    config: &AdditionsConfig,
) -> Vec<Written> {
    let moves = Locations::read(work).noted("roots", "moves-unread");
    let moves = moves.unwrap_or_default();
    let part = Named {
        branch,
        moves: &moves,
    };
    let mut written = Vec::new();
    for root in root_sources(work) {
        let Some(next) = firmed(&root, &part, config) else {
            continue;
        };
        let base = store::hash(root.source.as_bytes());
        // The publication stands either way: the draft word is only for who reads the file.
        let kept = store
            .write_inside(work, Path::new(&root.id), next.as_bytes(), &base)
            .noted("roots", "firm-mark-not-written");
        if kept.is_some() {
            written.push(Written {
                path: PathBuf::from(&root.id),
                before: Some(root.source.into_bytes()),
                after: Some(next.into_bytes()),
            });
        }
    }
    written
}
