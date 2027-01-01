//! What the roots tell the page of the open one and the list of them.

use crate::roots::payload::{RootCatalogue, RootSummary};

#[derive(Debug, Clone)]
pub enum RootsEvent {
    /// The revision Vivarium left the root whose page is open at: whoever wrote it, the page or anything else.
    Written { root: String, revision: String },
    /// Files of roots of `work` changed and their list says nothing else of them: the revision each has now, for its row.
    Revised {
        work: String,
        roots: Vec<(String, String)>,
    },
    /// The list of the roots of `work` says something else: one more or one less, a name, a type, a state, a group.
    Relisted { work: String },
}

impl RootsEvent {
    /// What to tell the list of `work`, last read as `before` and now as `now`; nothing when it stands as it was.
    pub(crate) fn of_the_list(
        work: &str,
        before: &RootCatalogue,
        now: &RootCatalogue,
    ) -> Option<Self> {
        let mut revised = Vec::new();
        let mut says_the_same = before.types == now.types
            && before.groups == now.groups
            && before.roots.len() == now.roots.len();
        for (was, is) in before.roots.iter().zip(&now.roots) {
            let revision = is.revision.clone();
            if was.revision != revision {
                revised.push((is.id.clone(), revision.clone()));
            }
            says_the_same &= *is
                == RootSummary {
                    revision,
                    ..was.clone()
                };
        }
        let work = work.to_owned();
        if !says_the_same {
            return Some(Self::Relisted { work });
        }
        (!revised.is_empty()).then_some(Self::Revised {
            work,
            roots: revised,
        })
    }
}
