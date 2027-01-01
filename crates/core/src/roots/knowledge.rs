/// What is established about a root's knowledge at a point in the work.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Knowledge {
    Unknown,
    Draft,
    Known,
}

/// Projects a declaration onto an ordered sequence of branches.
#[must_use]
pub fn knowledge_at(since: usize, through: usize, draft: bool) -> Knowledge {
    if since > through {
        Knowledge::Unknown
    } else if draft {
        Knowledge::Draft
    } else {
        Knowledge::Known
    }
}
