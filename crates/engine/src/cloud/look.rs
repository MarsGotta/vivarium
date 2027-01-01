//! The last look at a join, before anything is written or recorded: what was made of a question, or of anything else of the copy
//! that no file both histories agree on holds, is asked of the disk as the landing will ask it, and is left out, whole, when it
//! cannot be written. A file of the versions that does not match means her folder changed, and the turn is made again.

use super::free::as_expected;
use super::join::{Joining, Unread};
use crate::store::Directory;

/// Leaves out every group with a path the landing would refuse.
pub(super) fn last(joining: &mut Joining<'_>) -> Result<(), Unread> {
    let space = Directory::open(joining.git.root()).map_err(|_| Unread)?;
    for group in std::mem::take(&mut joining.extras) {
        let writes = &joining.join.writes;
        let mut theirs = writes.iter().filter(|side| group.contains(&side.path));
        if theirs.all(|side| as_expected(&space, side, writes)) {
            continue;
        }
        let join = &mut joining.join;
        join.writes.retain(|side| !group.contains(&side.path));
        join.questions
            .retain(|question| !group.contains(&question.file()));
        // The joined version says what the folder will hold, which is not what the copy's does.
        join.anew = true;
    }
    Ok(())
}
