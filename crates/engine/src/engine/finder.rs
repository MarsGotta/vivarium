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
use crate::{error::EngineError, store::Directory, tree};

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
    /// The header image of a part: the file beside the part that its front matter names.
    #[serde(rename_all = "camelCase")]
    PartCover { work_id: String, branch_id: String },
    /// The HTML and the PDF of a part, where the author last saved them.
    #[serde(rename_all = "camelCase")]
    Outputs { work_id: String, branch_id: String },
    /// A file of the space that is in no work: the voice, a skill, a note of the author's.
    #[serde(rename_all = "camelCase")]
    File { path: String },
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
}

/// What was saved of a part, in the folder kept for its work: the folder outside the work that the author chose.
fn outputs_of(
    state: &super::State,
    work_id: &str,
    branch_id: &str,
) -> Result<PathBuf, EngineError> {
    let missing = || EngineError::NotFound(branch_id.to_owned());
    let work = state.work(work_id)?;
    let folder = crate::outputs::folder_of(state.root()?, work_id)?.ok_or_else(missing)?;
    let folder = crate::outputs::check_folder(&folder, &work)?;
    crate::outputs::shown(&folder, branch_id)
}

/// The file of a branch or of one of the work's documents.
fn branch_file(work: &Path, id: &str) -> Result<PathBuf, EngineError> {
    tree::resolve(work, id).ok_or_else(|| EngineError::NotFound(id.to_owned()))
}

/// A file of the space, which must be there as a plain file and stay inside it.
fn space_file(root: &Path, id: &str) -> Result<PathBuf, EngineError> {
    let relative = Path::new(id);
    let inside = relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    if !inside || id.is_empty() {
        return Err(EngineError::NotFound(id.to_owned()));
    }
    Directory::open(root)
        .and_then(|space| space.open_regular(relative))
        .map_err(|_| EngineError::NotFound(id.to_owned()))?;
    Ok(root.join(relative))
}

/// The header image of a part, which must be a plain file beside the part, in the part's own folder of pictures.
fn cover_file(work: &Path, branch_id: &str) -> Result<PathBuf, EngineError> {
    let missing = || EngineError::NotFound(branch_id.to_owned());
    let part = branch_file(work, branch_id)?;
    let source = fs::read_to_string(&part).map_err(|_| missing())?;
    let cover = vivarium_core::part_cover(&source).ok_or_else(missing)?;
    let relative = Path::new(&cover.path);
    let inside = relative
        .components()
        .all(|piece| matches!(piece, Component::Normal(_)));
    let beside = relative.starts_with(
        vivarium_core::assets_folder(branch_id)
            .and_then(|folder| folder.rsplit('/').next().map(str::to_owned))
            .unwrap_or_default(),
    );
    if !inside || !beside {
        return Err(missing());
    }
    let folder = part.parent().ok_or_else(missing)?;
    let path = fs::canonicalize(folder.join(relative)).map_err(|_| missing())?;
    path.starts_with(work).then_some(path).ok_or_else(missing)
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
