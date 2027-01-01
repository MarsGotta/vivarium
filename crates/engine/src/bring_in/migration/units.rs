//! What the conversion is made of: a list of units, each one a file of the author's current folder and what
//! it becomes, and where its original is archived.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use vivarium_core::relative;

use super::conflicts::Found;
use super::view::HandFile;
use crate::base::names;
use crate::store;

/// What a root's text is made of.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "from", rename_all = "camelCase")]
pub(crate) enum RootBody {
    /// What follows the heading of the file the root comes from.
    AfterHeading,
    /// A range of the file the root comes from.
    Span {
        start: usize,
        end: usize,
        hash: String,
    },
    /// Text that was written when the conversion was planned.
    Text { text: String },
    /// What follows the heading of the file the root comes from, after a line the file says of itself.
    Described { description: String },
}

/// What another source says of a thing a root is already made of.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct RootMore {
    /// The original it comes from, relative to the space.
    pub(crate) source: String,
    /// What it says.
    pub(crate) body: RootBody,
    /// What it is called where the root puts it, after a rule.
    pub(crate) label: String,
}

/// A piece of a file made of ranges of another one.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "piece", rename_all = "camelCase")]
pub(crate) enum Piece {
    /// Text that was written when the conversion was planned.
    Text { text: String },
    /// A range of the source file, byte for byte.
    Source { start: usize, end: usize },
    /// A range of the source file that is a comment, as the paragraph it says: without the comment's marks
    /// and the word «nota:» that opens it.
    Plain { start: usize, end: usize },
}

/// How a file the conversion makes gets its bytes.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "make", rename_all = "camelCase")]
pub(crate) enum Make {
    /// Text that was written when the conversion was planned.
    Text { text: String },
    /// A root made of a file of the bible, of a section of one or of a note of a graph.
    Root {
        kind: String,
        folder: String,
        title: String,
        source: String,
        aliases: Vec<String>,
        lines: Vec<String>,
        body: RootBody,
        /// What other sources say of the same thing, in the order they are put after the first.
        #[serde(default)]
        more: Vec<RootMore>,
        /// The links the author declared from it to other roots, each one «Name: label», until they are
        /// resolved to the roots they name.
        #[serde(default)]
        bonds: Vec<String>,
        /// The kit the work is brought in with: its fields take the rows of a data sheet in the root's text.
        #[serde(default)]
        kit: String,
    },
    /// A part made of a part of the manuscript.
    Part {
        source: String,
        title: String,
        order: u32,
        published: Option<String>,
        /// The label of its own, when a word of its own opened it.
        #[serde(default)]
        label: Option<String>,
        /// The type it has: a part, or an eve. A journal from before types says none: a part.
        #[serde(default = "part_type")]
        level: String,
        /// Whether its title is the author's own words and goes also as her name for it.
        #[serde(default)]
        named: bool,
        /// Whether the author approved it.
        #[serde(default)]
        approved: bool,
        /// The day it is scheduled for.
        #[serde(default)]
        planned: Option<String>,
    },
    /// A file made of ranges of one file, with text written when the conversion was planned: the branches
    /// of a file that holds many, and the editorial notes it gave up.
    Compose {
        source: String,
        /// The hash of the source as it was when the ranges were taken.
        hash: String,
        pieces: Vec<Piece>,
        /// Whether the links of the text go where their targets are now: the notes and the plans of the
        /// episodes and chapters, never the prose of a part. A file whose links stay as they are is the prose
        /// of a part with scenes, and gets its scene markers.
        #[serde(default)]
        links: bool,
    },
    /// Text written when the conversion was planned, out of a file whose links it keeps: they go where their
    /// targets are now.
    Moved {
        text: String,
        source: String,
        /// Whether it is the whole of what the source says, so that a link to a place in the source finds it.
        #[serde(default)]
        whole: bool,
        /// The headings of the source whose text this file holds, as a link names them.
        #[serde(default)]
        claims: Vec<String>,
    },
    /// A document of the work made of a whole file: the tone, the Zeed, the outline.
    Document { kind: String, source: String },
    /// A copy of a file, byte for byte.
    Raw { source: String },
    /// A file of hers that stays where it is, with its relative links pointing where their targets are now.
    /// Nothing else of it changes; the version from before holds it as it was.
    Rewrite {
        /// The file with its links as they will be.
        text: String,
        /// The hash of the file as it was when this was planned: a file she changed since is left as it is.
        base: String,
    },
    /// A file that was already there and that the author kept: nothing is made.
    Existing,
}

/// A file the conversion makes, with its path relative to the space.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Write {
    pub(crate) target: String,
    pub(crate) make: Make,
}

/// One step of the conversion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Unit {
    pub(crate) label: String,
    /// Originals that go to the archive, relative to the space.
    pub(crate) moves: Vec<String>,
    /// Where each original goes, relative to the space: chosen before anything moves, so that no
    /// destination is taken. Empty in a journal that predates it: the usual path under `archive/`.
    #[serde(default)]
    pub(crate) to: Vec<String>,
    pub(crate) writes: Vec<Write>,
}

fn part_type() -> String {
    "part".to_owned()
}

impl Make {
    /// Whether the conversion has a file to make: a file the author kept is left as it is.
    pub(super) fn makes_a_file(&self) -> bool {
        !matches!(self, Make::Existing)
    }
}

impl Unit {
    /// Whether the unit counts as one of the files converted.
    pub(crate) fn counted(&self) -> bool {
        !self.moves.is_empty()
    }
}

/// Where an original goes: the same path under the folder's `archive/`. The folder's own `index.md` is the
/// one name the conversion's archive index needs, so it is kept as `legacy-index.md`.
pub(crate) fn archive_of(folder: &str, original: &str) -> String {
    let rest = original
        .strip_prefix(&format!("{folder}/"))
        .unwrap_or(original);
    if rest == "index.md" {
        return format!("{folder}/archive/legacy-index.md");
    }
    format!("{folder}/archive/{rest}")
}

/// Where the original of a unit was, or will be, archived.
pub(crate) fn destination(units: &[Unit], folder: &str, original: &str) -> String {
    units
        .iter()
        .find_map(|unit| {
            let at = unit.moves.iter().position(|moved| moved == original)?;
            unit.to.get(at).filter(|to| !to.is_empty()).cloned()
        })
        .unwrap_or_else(|| archive_of(folder, original))
}

/// A name for each archived original that nothing holds yet, in the space or among the other originals:
/// a clash gets a number before its extension, so the conversion cannot stop in the middle for it.
pub(super) fn assign_destinations(space: &Path, folder: &str, units: &mut [Unit]) {
    let mut taken: BTreeSet<String> = BTreeSet::new();
    for unit in units.iter_mut() {
        let mut to = Vec::new();
        for (at, original) in unit.moves.iter().enumerate() {
            // What was named for it when it was planned stands: the originals of the whole space are kept in
            // the space's own archive, not a work's.
            let wanted = unit
                .to
                .get(at)
                .filter(|to| !to.is_empty())
                .cloned()
                .unwrap_or_else(|| archive_of(folder, original));
            let free = |path: &str| {
                !taken.contains(&names::nfc(path).to_lowercase())
                    && fs::symlink_metadata(space.join(path)).is_err()
            };
            let chosen = if free(&wanted) {
                wanted
            } else {
                let (stem, ext) = wanted.rsplit_once('.').unwrap_or((&wanted, "md"));
                (2..)
                    .map(|n| format!("{stem}-{n}.{ext}"))
                    .find(|candidate| free(candidate))
                    .unwrap_or(wanted)
            };
            taken.insert(names::nfc(&chosen).to_lowercase());
            to.push(chosen);
        }
        unit.to = to;
    }
}

/// What the conversion is made of, and what it leaves for the author.
pub(crate) struct Built {
    pub(crate) units: Vec<Unit>,
    /// The files that are already there and that the author has to decide about.
    pub(crate) conflicts: Vec<Found>,
    pub(crate) by_hand: Vec<HandFile>,
    pub(crate) drafts: u32,
    /// The links the author declared to a name that no root answers to, as «Root: name».
    pub(crate) unresolved: Vec<String>,
}

pub(super) fn hash_of(text: &str) -> String {
    store::hash(text.as_bytes())
}

/// The list of the originals in the archive and what replaces each one.
pub(super) fn archive_index(folder: &str, units: &[Unit]) -> Unit {
    let archive = format!("{folder}/archive");
    let mut text = String::from(
        "---\ntype: Reference\ntitle: \"Originales archivados\"\nstatus: deprecated\n---\n\n# Originales archivados\n\nLo que había en la carpeta antes de traerla a Vivarium, tal como estaba, y lo que lo sustituye.\n\n",
    );
    for unit in units {
        for original in &unit.moves {
            let kept = destination(units, folder, original);
            let link = relative(&archive, &kept);
            let shown = kept
                .strip_prefix(&format!("{archive}/"))
                .unwrap_or(&kept)
                .to_owned();
            text.push_str(&format!("- [{shown}]({link})"));
            let replaced: Vec<String> = unit
                .writes
                .iter()
                .map(|write| {
                    let link = relative(&archive, &write.target);
                    format!(
                        "[{}]({link})",
                        write
                            .target
                            .strip_prefix(&format!("{folder}/"))
                            .unwrap_or(&write.target)
                    )
                })
                .collect();
            if !replaced.is_empty() {
                text.push_str(" → ");
                text.push_str(&replaced.join(", "));
            }
            text.push('\n');
        }
    }
    Unit {
        to: Vec::new(),
        label: "Archivo".to_owned(),
        moves: Vec::new(),
        writes: vec![Write {
            target: format!("{archive}/index.md"),
            make: Make::Text { text },
        }],
    }
}

/// Here, and not beside the voice, so that the test keeps its name.
#[cfg(test)]
mod practice_tests {
    use super::super::planner::voice::practice_now_text;
    use crate::base::error::EngineError;
    use crate::kit;

    #[test]
    fn the_guide_brought_in_practises_what_its_log_says_comes_next_with_its_day()
    -> Result<(), EngineError> {
        let kit = kit::default_kit()?.kit;
        let guide = "# Guía\n\n## Dónde estás\n\nA 26 de noviembre, cuatro capítulos.\n\n## Bitácora de práctica\n\n| Parte | Qué salió | Qué sigue |\n| --- | --- | --- |\n| 6 · Aida (II) | 11 de diciembre: frenó. | En el capítulo 7, dejar que el gesto diga el tono. |\n";
        assert_eq!(
            practice_now_text(guide, &kit.bring_in).as_deref(),
            Some(
                "En el capítulo 7, dejar que el gesto diga el tono.\n\n_Anotado el 11 de diciembre_"
            )
        );
        // With no log, the section the kit names still says it, as before.
        assert_eq!(
            practice_now_text(
                "# Guía\n\n## Dónde estás\n\nA 26 de noviembre.\n",
                &kit.bring_in
            )
            .as_deref(),
            Some("A 26 de noviembre.")
        );
        Ok(())
    }
}
