//! What the manuscript becomes: its branches in tree order and the editorial notes their prose gave up.

mod layout;

use std::collections::{BTreeMap, BTreeSet};

use vivarium_core::{Kit, PartState, Span, StatusRow, split_manuscript};

use super::documents::guide_rows;
use crate::bring_in::migration::record::Record;
use crate::bring_in::migration::scan::{Role, Scan};

/// How the file of a branch gets its text.
#[derive(Debug, Clone)]
pub(crate) enum BranchMade {
    /// A folder of the author's manuscript: the branch has no text of its own.
    Level,
    /// A part kept in a file of its own, with its front matter.
    Part(String),
    /// Ranges of a file that holds many branches.
    Slice { source: String, spans: Vec<Span> },
}

/// A branch of the migrated work: an episode, a chapter or a part.
#[derive(Debug, Clone)]
pub(crate) struct Branch {
    /// What it is called in decisions: the folder or file it comes from, or a place in a file.
    pub(crate) legacy: String,
    pub(crate) level: String,
    pub(crate) title: String,
    /// What the kit's label for it says: «Episodio 1», or the word that opened it.
    pub(crate) label: String,
    pub(crate) order: u32,
    /// Whether a word of its own opened it, such as «Víspera»: its label is that word and its title.
    pub(crate) opening: bool,
    /// The file it becomes, relative to the folder.
    pub(crate) target: String,
    pub(crate) made: BranchMade,
    pub(crate) parent: Option<String>,
    pub(crate) published: Option<String>,
    /// Where it stands: a draft unless the author, its own front matter or the guide say more.
    pub(crate) state: PartState,
    /// The day it is scheduled for, when it is.
    pub(crate) planned: Option<String>,
    /// Who tells it, when the author said so under its heading.
    pub(crate) narrator: Option<String>,
    /// What the guide says of the state of its chapter.
    pub(crate) hint: Option<String>,
}

/// The editorial notes of one file: the notes file they go to and what each part gave.
#[derive(Debug, Clone)]
pub(crate) struct NotesFile {
    pub(crate) source: String,
    pub(crate) target: String,
    pub(crate) title: String,
    /// The place each was found in, and its ranges in the file.
    pub(crate) found: Vec<(String, Vec<Span>)>,
}

/// The branches the manuscript becomes, and the notes it gave up.
#[derive(Debug, Clone, Default)]
pub(crate) struct Manuscript {
    pub(crate) branches: Vec<Branch>,
    pub(crate) notes: Vec<NotesFile>,
}

/// What is gathered while the headings of one file are walked: how many branches of each level each one
/// holds, and the editorial notes found.
#[derive(Default)]
struct Walk {
    siblings: BTreeMap<String, u32>,
    notes: Vec<(String, Vec<Span>)>,
}

/// What the heading of a branch of a file that holds many says of it.
struct Facts {
    id: String,
    level: String,
    order: u32,
    label: String,
    title: String,
    chapter: Option<u32>,
    chain: Vec<String>,
    published: Option<String>,
    state: PartState,
    planned: Option<String>,
    narrator: Option<String>,
    hint: Option<String>,
    base: String,
    parent: Option<String>,
}

/// The place in the file of a branch of a file that holds many.
#[derive(Clone)]
struct Place {
    id: String,
    dir: String,
    chain: Vec<String>,
    chapter: Option<u32>,
    label: String,
}

struct Layout<'a> {
    record: &'a Record,
    kit: &'a Kit,
    rows: &'a [StatusRow],
    out: Vec<Branch>,
    notes: Vec<NotesFile>,
    episodes: BTreeMap<String, String>,
    chapters: BTreeMap<String, String>,
    by_parent: BTreeMap<String, u32>,
    /// The folders of branches made so far, so that two headings with one number keep two folders.
    dirs: BTreeSet<String>,
    /// How many pieces of each type that opens with a word of its own («Víspera») the files hold so far.
    openings: BTreeMap<String, u32>,
    /// The chapters made, by number: where they are and the file they come from, for the parts the guide
    /// lists and the manuscript does not have.
    chapters_made: BTreeMap<u32, (Place, String)>,
}

/// The branches the manuscript becomes, in tree order, and the editorial notes it gave up.
pub(crate) fn manuscript(scan: &Scan, record: &Record, kit: &Kit) -> Manuscript {
    let rows = guide_rows(scan, kit);
    let mut layout = Layout {
        record,
        kit,
        rows: &rows,
        out: Vec::new(),
        notes: Vec::new(),
        episodes: BTreeMap::new(),
        chapters: BTreeMap::new(),
        by_parent: BTreeMap::new(),
        dirs: BTreeSet::new(),
        openings: BTreeMap::new(),
        chapters_made: BTreeMap::new(),
    };
    for part in scan.of(Role::Part) {
        let parts: Vec<&str> = part.rel.split('/').collect();
        if parts.len() == 2
            && let Some(text) = part.text.as_deref()
            && let Some(nodes) = split_manuscript(text, kit)
        {
            layout.split(part, &nodes);
            continue;
        }
        let mut folder = "branches".to_owned();
        let mut parent = None;
        let mut chain = Vec::new();
        if parts.len() >= 3 {
            folder = layout.episode(&parts);
            parent = Some(format!("{}/{}", parts[0], parts[1]));
            chain.push(format!("{}/{}", parts[0], parts[1]));
        }
        if parts.len() == 4 {
            folder = layout.chapter(&parts, &folder);
            parent = Some(format!("{}/{}/{}", parts[0], parts[1], parts[2]));
            chain.insert(0, format!("{}/{}/{}", parts[0], parts[1], parts[2]));
        }
        layout.part(part, &folder, parent, chain);
    }
    layout.fill_parts();
    let mut branches = layout.out;
    containers_follow_their_parts(&mut branches);
    Manuscript {
        branches,
        notes: layout.notes,
    }
}

/// A chapter or an episode whose parts are all published is published, on the day of the last one. The
/// engine reads a container's state from what it holds when it shows it; this makes the file say the same.
fn containers_follow_their_parts(branches: &mut [Branch]) {
    // The deepest first: a chapter is settled before the episode that holds it.
    let mut order: Vec<usize> = (0..branches.len()).collect();
    order.sort_by_key(|&at| std::cmp::Reverse(depth_of_branch(branches, at)));
    for at in order {
        let own = branches[at].legacy.clone();
        let below: Vec<&Branch> = branches
            .iter()
            .filter(|branch| branch.parent.as_deref() == Some(own.as_str()))
            .collect();
        let all_published = !below.is_empty()
            && below
                .iter()
                .all(|branch| branch.state == PartState::Published);
        if !all_published || branches[at].state == PartState::Published {
            continue;
        }
        let last = below
            .iter()
            .filter_map(|branch| branch.published.clone())
            .max();
        branches[at].state = PartState::Published;
        branches[at].published = last;
        branches[at].planned = None;
    }
}

/// How many branches sit above this one.
fn depth_of_branch(branches: &[Branch], at: usize) -> usize {
    let mut depth = 0;
    let mut parent = branches[at].parent.clone();
    while let Some(id) = parent {
        depth += 1;
        parent = branches
            .iter()
            .find(|branch| branch.legacy == id)
            .and_then(|branch| branch.parent.clone());
    }
    depth
}

/// The branches the manuscript becomes, in tree order.
pub(crate) fn branches(scan: &Scan, record: &Record, kit: &Kit) -> Vec<Branch> {
    manuscript(scan, record, kit).branches
}
