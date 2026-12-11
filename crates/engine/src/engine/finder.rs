//! Where things are on the author's computer, for the commands that show them in the Finder or open
//! them in the program the Mac assigns. The UI names what it means by an identifier; the engine
//! resolves it to a path, so the UI never builds one and never reaches outside the space.

use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Engine, lock};
use crate::{error::EngineError, tree};

/// What the author asks to see: the space, a work, one of its branches or documents, or one root.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum RevealTarget {
    /// The author space's folder.
    Space,
    /// A work's folder.
    #[serde(rename_all = "camelCase")]
    Work { work_id: String },
    /// A branch of a work, or one of the work's root documents.
    #[serde(rename_all = "camelCase")]
    Branch { work_id: String, branch_id: String },
    /// A root of a work.
    #[serde(rename_all = "camelCase")]
    Root { work_id: String, root_id: String },
}

/// The page of System Settings that the app sends the author to. The names are the app's; the
/// addresses stay in the app crate, so the UI never writes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SystemPane {
    /// Privacy and Security, where the microphone is allowed.
    Microphone,
    /// Accessibility, where the system voices are managed.
    SpokenContent,
}

impl Engine {
    /// The path a target names, which exists now.
    ///
    /// # Errors
    /// When the app was not launched on a space, the identifier names nothing inside it, or what it
    /// names is no longer there.
    pub fn reveal_path(&self, target: &RevealTarget) -> Result<PathBuf, EngineError> {
        let state = lock(&self.state);
        let path = match target {
            RevealTarget::Space => state.root()?.to_path_buf(),
            RevealTarget::Work { work_id } => state.work(work_id)?,
            RevealTarget::Branch { work_id, branch_id } => {
                let work = state.work(work_id)?;
                tree::resolve(&work, branch_id)
                    .ok_or_else(|| EngineError::NotFound(branch_id.clone()))?
            }
            RevealTarget::Root { work_id, root_id } => root_file(&state.work(work_id)?, root_id)?,
        };
        path.exists()
            .then_some(path.clone())
            .ok_or_else(|| EngineError::NotFound(path.display().to_string()))
    }
}

/// The Markdown file of a root, which must be inside the work's `roots/` folder.
fn root_file(work: &Path, id: &str) -> Result<PathBuf, EngineError> {
    let relative = Path::new(id);
    let inside = relative.starts_with("roots")
        && relative
            .extension()
            .is_some_and(|extension| extension == "md")
        && relative
            .components()
            .all(|part| matches!(part, Component::Normal(_)));
    if !inside {
        return Err(EngineError::NotFound(id.to_owned()));
    }
    let path =
        fs::canonicalize(work.join(relative)).map_err(|_| EngineError::NotFound(id.to_owned()))?;
    path.starts_with(work)
        .then_some(path)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    type Tested = Result<(), Box<dyn std::error::Error>>;

    /// A space with the work "tidewater", one branch, one root and one document, and an engine on it.
    fn engine_on_a_space()
    -> Result<(tempfile::TempDir, Engine, PathBuf), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        let root = fs::canonicalize(space.path())?;
        let work = root.join("tidewater");
        fs::create_dir_all(work.join("branches"))?;
        fs::create_dir_all(work.join("roots"))?;
        for (file, text) in [
            (root.join("vivarium.yml"), ""),
            (work.join("index.md"), "---\nokf_version: \"0.3\"\n---\n"),
            (work.join("branches/part-2.md"), "La marea subía."),
            (work.join("roots/iris.md"), "Iris"),
            (work.join("tone.md"), "Tono"),
            (root.join("outside.md"), "Fuera"),
        ] {
            fs::write(file, text)?;
        }
        let (events, _inbox) = std::sync::mpsc::channel();
        let engine = Engine::start(events, || "2026-12-11T12:00:00Z".to_owned())?;
        engine.restore_space(root.join(".test-settings.json"), Some(&root));
        Ok((space, engine, work))
    }

    fn branch(id: &str) -> RevealTarget {
        RevealTarget::Branch {
            work_id: "tidewater".into(),
            branch_id: id.into(),
        }
    }

    // reveal-1. The engine resolves each target to a path inside the space.
    #[test]
    fn each_target_resolves_to_its_path_inside_the_space() -> Tested {
        let (space, engine, work) = engine_on_a_space()?;
        let root = fs::canonicalize(space.path())?;

        assert_eq!(engine.reveal_path(&RevealTarget::Space)?, root);
        assert_eq!(
            engine.reveal_path(&RevealTarget::Work {
                work_id: "tidewater".into()
            })?,
            work
        );
        assert_eq!(
            engine.reveal_path(&branch("branches/part-2.md"))?,
            work.join("branches/part-2.md")
        );
        assert_eq!(
            engine.reveal_path(&branch("tone.md"))?,
            work.join("tone.md")
        );
        assert_eq!(
            engine.reveal_path(&RevealTarget::Root {
                work_id: "tidewater".into(),
                root_id: "roots/iris.md".into()
            })?,
            work.join("roots/iris.md")
        );
        Ok(())
    }

    // reveal-2. What is gone, or lies outside the work, is not found and nothing is guessed.
    #[test]
    fn a_missing_or_outside_target_is_not_found() -> Tested {
        let (_space, engine, work) = engine_on_a_space()?;
        fs::remove_file(work.join("branches/part-2.md"))?;

        for target in [
            branch("branches/part-2.md"),
            branch("../outside.md"),
            branch("branches/../../outside.md"),
            RevealTarget::Work {
                work_id: "../tidewater".into(),
            },
            RevealTarget::Work {
                work_id: "nowhere".into(),
            },
            RevealTarget::Root {
                work_id: "tidewater".into(),
                root_id: "roots/../../outside.md".into(),
            },
            RevealTarget::Root {
                work_id: "tidewater".into(),
                root_id: "roots/gone.md".into(),
            },
        ] {
            assert!(
                matches!(engine.reveal_path(&target), Err(EngineError::NotFound(_))),
                "{target:?} is not found"
            );
        }
        Ok(())
    }
}
