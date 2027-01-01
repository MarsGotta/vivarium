//! What a join is about to write, kept inside `.git` while it is written: a round that is cut, by a full disk or the app being
//! killed, is finished by the next one as it was decided, instead of being read as changes of hers.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::join::{Join, Side};
use super::questions::Question;
use crate::store::hash;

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
    #[serde(default)]
    moved: Vec<(String, String)>,
    /// The paths the disk cannot hold.
    #[serde(default)]
    carried: Vec<String>,
    /// The hash of the files beside it, in the order of `writes`. None in the plan of a version that did not keep them.
    #[serde(default)]
    hashes: Option<Vec<Hashes>>,
}

/// The hash of what a file held, and of what it will hold.
type Hashes = [Option<String>; 2];

fn hashes(writes: &[Side]) -> Vec<Hashes> {
    let said = |bytes: &Option<Vec<u8>>| bytes.as_deref().map(hash);
    (writes.iter())
        .map(|side| [said(&side.was), said(&side.now)])
        .collect()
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
        moved: landing.join.moved.clone(),
        carried: (landing.join.writes.iter())
            .filter(|side| side.carried)
            .map(|side| side.path.clone())
            .collect(),
        writes: (landing.join.writes.iter())
            .map(|side| (side.path.clone(), side.was.is_some(), side.now.is_some()))
            .collect(),
        hashes: Some(hashes(&landing.join.writes)),
    };
    let mut file = tempfile::NamedTempFile::new_in(&folder)?;
    serde_json::to_writer(&mut file, &plan)?;
    file.persist(folder.join(PLAN))
        .map_err(|error| error.error)?;
    Ok(())
}

/// The landing that was cut, when there is one whole: with the power gone, the plan may be on the disk and a file of it only in part.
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
    if plan.hashes.is_some_and(|kept| kept != hashes(&writes)) {
        return None;
    }
    Some(Landing {
        ours: plan.ours,
        theirs: plan.theirs,
        ahead: plan.ahead,
        device: plan.device,
        join: Join {
            writes,
            questions: plan.questions,
            moved: plan.moved,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn kept() -> io::Result<tempfile::TempDir> {
        let root = tempfile::tempdir()?;
        let side = Side {
            path: "tidewater/iris.md".to_owned(),
            was: Some(b"The lamp stayed off.\n".to_vec()),
            now: Some(b"The lamp stayed lit.\n".to_vec()),
            carried: false,
        };
        let landing = Landing {
            ours: "ours".to_owned(),
            theirs: "theirs".to_owned(),
            ahead: false,
            device: "iPhone".to_owned(),
            join: Join {
                writes: vec![side],
                questions: Vec::new(),
                moved: Vec::new(),
                anew: false,
            },
        };
        save_landing(root.path(), &landing)?;
        Ok(root)
    }

    #[test]
    fn a_landing_with_a_file_that_is_not_whole_is_none() -> io::Result<()> {
        for file in ["0.was", "0.now", PLAN] {
            let root = kept()?;
            assert!(landing(root.path()).is_some());
            let file = folder(root.path()).join(file);
            let bytes = std::fs::read(&file)?;
            std::fs::write(&file, &bytes[..bytes.len() / 2])?;
            assert!(landing(root.path()).is_none(), "{}", file.display());
        }
        Ok(())
    }

    #[test]
    fn a_landing_kept_by_a_version_without_hashes_is_still_finished() -> io::Result<()> {
        let root = kept()?;
        let file = folder(root.path()).join(PLAN);
        let mut plan: serde_json::Value = serde_json::from_slice(&std::fs::read(&file)?)?;
        let hashes = plan.as_object_mut().and_then(|plan| plan.remove("hashes"));
        assert!(hashes.is_some());
        std::fs::write(&file, plan.to_string())?;
        assert!(landing(root.path()).is_some());
        Ok(())
    }
}
