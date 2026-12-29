//! What publishing a part does to what was added from it: the footnotes stop saying «draft», and a
//! root born from it stops being one.

use crate::trouble_log::Heeded;
use std::path::Path;

use vivarium_core::{Document, Fact, RootHeader, facts, split, without_note_word};

use crate::kit::AdditionsConfig;
use crate::roots::{RootSource, reference_path, root_sources};
use crate::store::{self, Directory, Store};

fn points_to(root: &str, href: &str, branch: &str) -> bool {
    reference_path(root, href).is_some_and(|path| path == Path::new(branch))
}

/// The footnoted facts of `root` that come from `branch` and still say they are drafts.
pub(crate) fn draft_facts(root: &RootSource, branch: &str, config: &AdditionsConfig) -> Vec<Fact> {
    let said = format!(", {}", config.draft_note);
    facts(&root.source)
        .into_iter()
        .filter(|fact| {
            !config.draft_note.is_empty()
                && fact.tail.contains(&said)
                && fact
                    .link
                    .as_ref()
                    .is_some_and(|(_, href)| points_to(&root.id, href, branch))
        })
        .collect()
}

/// The header of a draft root that names `branch` among its sources, turned firm.
fn born_here(root: &str, file: &str, branch: &str) -> Option<String> {
    let front = split(file).front;
    let header = RootHeader::read(front)?;
    let named = header
        .records("sources", &["resource".to_owned()])
        .into_iter()
        .filter_map(|cells| cells.first().copied().flatten())
        .any(|href| points_to(root, href, branch));
    let front = named.then(|| header.firmed()).flatten()?;
    Some(
        Document::parse(file.to_owned())
            .with_front(&front)
            .source()
            .to_owned(),
    )
}

/// The root's text once `branch` is published, or none when nothing in it changes.
fn firmed(root: &RootSource, branch: &str, config: &AdditionsConfig) -> Option<String> {
    let words = (!config.draft_note.is_empty()).then(|| {
        without_note_word(&root.source, &config.draft_note, |href| {
            points_to(&root.id, href, branch)
        })
    })?;
    let file = words.as_deref().unwrap_or(&root.source);
    born_here(&root.id, file, branch).or(words)
}

/// Turns firm what came from the branch that was just published. A root that another program
/// changed meanwhile is left as it is: the state of its facts is read from the part either way.
pub(crate) fn firm(store: &mut Store, work: &Directory, branch: &str, config: &AdditionsConfig) {
    for root in root_sources(work) {
        let Some(next) = firmed(&root, branch, config) else {
            continue;
        };
        let base = store::hash(root.source.as_bytes());
        // The publication stands either way: the draft word is only for who reads the file.
        store
            .write_inside(work, Path::new(&root.id), next.as_bytes(), &base)
            .noted("roots", "firm-mark-not-written");
    }
}
