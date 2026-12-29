//! What a join is about to write, kept inside `.git` while it is written: a round that is cut, by a full disk or the app being
//! killed, is finished by the next one as it was decided, instead of being read as changes of hers.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::join::{Join, Side};
use super::questions::Question;

const FOLDER: &str = "vivarium-cloud-landing";
const PLAN: &str = "plan.json";

/// A join on its way to the folder.
pub(crate) struct Landing {
    /// The version of this device that was joined, and the one of the copy.
    pub(crate) ours: String,
    pub(crate) theirs: String,
    pub(crate) ahead: bool,
    pub(crate) device: String,
    pub(crate) join: Join,
}

/// The plan as it is written: what each file held and will hold is beside it, one file for each.
#[derive(Serialize, Deserialize)]
struct Plan {
    ours: String,
    theirs: String,
    ahead: bool,
    device: String,
    questions: Vec<Question>,
    writes: Vec<(String, bool, bool)>,
    /// The paths the disk cannot hold.
    #[serde(default)]
    carried: Vec<String>,
}

fn folder(root: &Path) -> PathBuf {
    root.join(".git").join(FOLDER)
}

/// Keeps the landing, the plan last: without it there is nothing to finish.
pub(crate) fn save_landing(root: &Path, landing: &Landing) -> io::Result<()> {
    drop_landing(root);
    let folder = folder(root);
    std::fs::create_dir_all(&folder)?;
    for (at, side) in landing.join.writes.iter().enumerate() {
        for (bytes, kind) in [(&side.was, "was"), (&side.now, "now")] {
            if let Some(bytes) = bytes {
                std::fs::write(folder.join(format!("{at}.{kind}")), bytes)?;
            }
        }
    }
    let plan = Plan {
        ours: landing.ours.clone(),
        theirs: landing.theirs.clone(),
        ahead: landing.ahead,
        device: landing.device.clone(),
        questions: landing.join.questions.clone(),
        carried: (landing.join.writes.iter())
            .filter(|side| side.carried)
            .map(|side| side.path.clone())
            .collect(),
        writes: (landing.join.writes.iter())
            .map(|side| (side.path.clone(), side.was.is_some(), side.now.is_some()))
            .collect(),
    };
    let mut file = tempfile::NamedTempFile::new_in(&folder)?;
    serde_json::to_writer(&mut file, &plan)?;
    file.persist(folder.join(PLAN))
        .map_err(|error| error.error)?;
    Ok(())
}

/// The landing that was cut, when there is one whole.
pub(crate) fn landing(root: &Path) -> Option<Landing> {
    let folder = folder(root);
    let plan: Plan = serde_json::from_slice(&std::fs::read(folder.join(PLAN)).ok()?).ok()?;
    let mut writes = Vec::new();
    for (at, (path, was, now)) in plan.writes.into_iter().enumerate() {
        let read = |held: bool, kind: &str| match held {
            true => std::fs::read(folder.join(format!("{at}.{kind}")))
                .ok()
                .map(Some),
            false => Some(None),
        };
        let carried = plan.carried.contains(&path);
        writes.push(Side {
            carried,
            path,
            was: read(was, "was")?,
            now: read(now, "now")?,
        });
    }
    Some(Landing {
        ours: plan.ours,
        theirs: plan.theirs,
        ahead: plan.ahead,
        device: plan.device,
        join: Join {
            writes,
            questions: plan.questions,
            anew: false,
        },
    })
}

/// Lets go of it, the plan first.
pub(crate) fn drop_landing(root: &Path) {
    let folder = folder(root);
    let _ = std::fs::remove_file(folder.join(PLAN));
    let _ = std::fs::remove_dir_all(folder);
}
