//! What a work keeps under `.vivarium/` that hangs from the identifier of a branch. Whatever moves a branch, carries its files to
//! another device, takes back a change of the tree or names a new branch goes through these two lists, and no other.

use std::path::{Path, PathBuf};

macro_rules! branch_records {
    ($($name:ident => $folder:literal,)+) => {
        /// A record a work keeps of one branch alone, in a file named as the branch's own: `.vivarium/<folder>/<id>.json`.
        #[derive(Debug, Clone, Copy)]
        pub(crate) enum BranchRecord {
            $($name,)+
        }

        impl BranchRecord {
            pub(crate) const ALL: &[Self] = &[$(Self::$name),+];

            const fn folder(self) -> &'static str {
                match self {
                    $(Self::$name => $folder,)+
                }
            }
        }
    };
}

// The comments and where they are in the text are the two first: the notes of a part.
branch_records! {
    Comments => "leaves",
    Anchors => "comment-anchors",
    CommentDecisions => "comment-decisions",
    Drafts => "drafts",
    Close => "close",
}

impl BranchRecord {
    /// Where the records of this kind are, from the work's folder.
    pub(crate) fn directory(self) -> PathBuf {
        Path::new(".vivarium").join(self.folder())
    }

    /// The record of the branch `id`, from the work's folder.
    pub(crate) fn of(self, id: &str) -> PathBuf {
        self.directory().join(format!("{id}.json"))
    }
}

/// The records of a work that name branches inside them, as a value or as a key: a branch that moves is renamed in each.
const NAMING_BRANCHES: [&str; 5] = [
    "mention-dismissals.json",
    "publication.json",
    "presence.json",
    "metrics-set-aside.json",
    "paragraph-proposals.json",
];

/// Where the records that name branches are, from the work's folder.
pub(crate) fn naming_branches() -> impl Iterator<Item = PathBuf> {
    NAMING_BRANCHES
        .iter()
        .map(|name| Path::new(".vivarium").join(name))
}
