//! Where things are on the author's computer, for the commands that show them in the Finder or open
//! them in the program the Mac assigns. The UI names what it means by an identifier; the engine
//! resolves it to a path, so the UI never builds one and never reaches outside the space.

use std::path::{Path, PathBuf};

use crate::base::error::EngineError;
use crate::engine::{Engine, State};
use crate::library::finder::{RevealTarget, branch_file, cover_file, root_file, space_file};
use crate::publishing::outputs;

impl Engine {
    /// The path a target names, which exists now.
    ///
    /// # Errors
    /// When the app was not launched on a space, the identifier names nothing inside it, or what it
    /// names is no longer there.
    pub fn reveal_path(&self, target: &RevealTarget) -> Result<PathBuf, EngineError> {
        let state = self.state();
        let path = match target {
            RevealTarget::Space => state.root().map(Path::to_path_buf),
            RevealTarget::Work { work_id } => state.work(work_id),
            RevealTarget::Branch { work_id, branch_id } => state
                .work(work_id)
                .and_then(|work| branch_file(&work, branch_id)),
            RevealTarget::Root { work_id, root_id } => state
                .work(work_id)
                .and_then(|work| root_file(&work, root_id)),
            RevealTarget::PartCover { work_id, branch_id } => state
                .work(work_id)
                .and_then(|work| cover_file(&work, branch_id)),
            RevealTarget::Outputs { work_id, branch_id } => outputs_of(&state, work_id, branch_id),
            RevealTarget::File { path } => state.root().and_then(|root| space_file(root, path)),
        }?;
        path.exists()
            .then_some(path.clone())
            .ok_or_else(|| EngineError::NotFound(path.display().to_string()))
    }

    /// The same for what is to be opened in the program the Mac assigns. What was saved of a part sits in a
    /// folder a setting names: it is shown in the Finder, never opened.
    ///
    /// # Errors
    /// When the target is what was saved of a part, and as [`Engine::reveal_path`].
    pub fn openable_path(&self, target: &RevealTarget) -> Result<PathBuf, EngineError> {
        if matches!(target, RevealTarget::Outputs { .. }) {
            return Err(EngineError::Invalid(
                "what was saved is only shown in the Finder".to_owned(),
            ));
        }
        self.reveal_path(target)
    }
}

/// What was saved of a part, in the folder kept for its work: the folder outside the work that the author chose.
fn outputs_of(state: &State, work_id: &str, branch_id: &str) -> Result<PathBuf, EngineError> {
    let missing = || EngineError::NotFound(branch_id.to_owned());
    let work = state.work(work_id)?;
    let folder = outputs::folder_of(state.root()?, work_id)?.ok_or_else(missing)?;
    let folder = outputs::check_folder(&folder, &work)?;
    outputs::shown(&folder, branch_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::finder::RevealTarget;
    use std::fs;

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

    #[test]
    fn what_was_saved_is_never_opened_in_a_program() -> Tested {
        let (_space, engine, work) = engine_on_a_space()?;
        let saved = RevealTarget::Outputs {
            work_id: "tidewater".into(),
            branch_id: "branches/part-2.md".into(),
        };
        assert!(matches!(
            engine.openable_path(&saved),
            Err(EngineError::Invalid(_))
        ));
        assert_eq!(
            engine.openable_path(&branch("branches/part-2.md"))?,
            work.join("branches/part-2.md")
        );
        Ok(())
    }

    // reveal-3. A file of the space that is in no work resolves, and nothing outside the space does.
    #[test]
    fn a_file_of_the_space_resolves_and_nothing_outside_it_does() -> Tested {
        let (space, engine, _work) = engine_on_a_space()?;
        let root = fs::canonicalize(space.path())?;
        let file = |path: &str| RevealTarget::File { path: path.into() };
        assert_eq!(
            engine.reveal_path(&file("outside.md"))?,
            root.join("outside.md")
        );
        for path in [
            "",
            "/etc/hosts",
            "../x.md",
            "tidewater/../../x.md",
            "gone.md",
        ] {
            assert!(engine.reveal_path(&file(path)).is_err(), "{path}");
        }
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
