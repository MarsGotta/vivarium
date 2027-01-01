//! «Se junta solo»: a text two devices changed in different places, told with what each brought. It is read from the versions of
//! each device and the one that joined them: nothing is written down for it.

use vivarium_core::joined_paragraphs;

use super::naming::Names;
use crate::cloud::payload::{CloudChange, CloudJoinedParagraph};
use crate::cloud::{self, FileChange, FileChangeKind, FileJoined, Joining};
use crate::store::Git;

/// The names of the two sides of a join, and the new paragraphs of one of its files with the side of each.
struct Sides {
    /// None for this Mac.
    ours: Option<String>,
    theirs: Option<String>,
}

impl Sides {
    fn of(git: &Git, joining: &Joining, this: &str) -> Self {
        let [_, ours, theirs] = &joining.sides;
        let named = |commit| cloud::device_of(git, commit).filter(|device| device != this);
        Sides {
            ours: named(ours),
            theirs: named(theirs),
        }
    }

    /// Whether the two sides can be told apart.
    fn apart(&self) -> bool {
        self.ours != self.theirs
    }
}

/// The new paragraphs of one joined file, each with the device it came from: none for this Mac.
pub(super) fn paragraphs(
    git: &Git,
    joining: &Joining,
    this: &str,
    path: &str,
) -> Vec<CloudJoinedParagraph> {
    let sides = Sides::of(git, joining, this);
    let [base, ours, theirs] = &joining.sides;
    let text = |commit: &str| cloud::text_at(git, commit, path);
    let texts = (text(base), text(ours), text(theirs), text(&joining.id));
    let (Some(base), Some(mine), Some(yours), Some(joined)) = texts else {
        return Vec::new();
    };
    if !sides.apart() {
        return Vec::new();
    }
    joined_paragraphs(&base, &mine, &yours, &joined)
        .into_iter()
        .map(|(from_theirs, text)| CloudJoinedParagraph {
            device: if from_theirs {
                sides.theirs.clone()
            } else {
                sides.ours.clone()
            },
            text: text.to_owned(),
        })
        .collect()
}

/// How many paragraphs each device brought, another device before this Mac; none unless both brought some.
fn counted(found: &[CloudJoinedParagraph]) -> Vec<FileJoined> {
    let mut counts: Vec<FileJoined> = Vec::new();
    for paragraph in found {
        match counts.iter_mut().find(|one| one.device == paragraph.device) {
            Some(one) => one.count += 1,
            None => counts.push(FileJoined {
                device: paragraph.device.clone(),
                count: 1,
            }),
        }
    }
    counts.sort_by_key(|one| one.device.is_none());
    if counts.len() == 2 {
        counts
    } else {
        Vec::new()
    }
}

fn file_of(
    git: &Git,
    names: &mut Names<'_>,
    joining: &Joining,
    this: &str,
    path: &str,
) -> Option<FileChange> {
    let joined = counted(&paragraphs(git, joining, this, path));
    if joined.is_empty() {
        return None;
    }
    let text = cloud::text_at(git, &joining.id, path);
    Some(FileChange {
        path: path.to_owned(),
        kind: FileChangeKind::Changed,
        title: names.in_a_row(path, text.as_deref()),
        tree: None,
        level: names.level(path),
        summary: None,
        joined,
        before: None,
        blob: String::new(),
    })
}

/// The joins of the list, each as a change of its own with its day.
pub(super) fn changes(git: &Git, names: &mut Names<'_>, this: &str) -> Vec<(String, CloudChange)> {
    cloud::joinings(git)
        .into_iter()
        .filter_map(|joining| {
            let files: Vec<FileChange> = joining
                .paths
                .iter()
                .filter_map(|path| file_of(git, names, &joining, this, path))
                .collect();
            let change = CloudChange {
                here: true,
                waiting: false,
                removed_tree: None,
                id: joining.id,
                at: joining.at,
                device: None,
                files,
            };
            (!change.files.is_empty()).then_some((joining.day, change))
        })
        .collect()
}
