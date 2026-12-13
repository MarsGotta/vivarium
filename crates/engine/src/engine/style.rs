//! The author's caps (Topes) and the dialogue dialect of each work: read, edited through the store,
//! and checked against a part. Nothing here asks a model.

use std::path::Path;

use vivarium_core::{caps_in, new_caps_file, parse_caps, scope_text, with_scope};

use super::{Engine, lock};
use crate::error::EngineError;
use crate::space;
use crate::store::{Directory, Store};
use crate::style::{
    CAPS_FILE, StyleCapsView, StyleReport, StyleWork, caps_of, dialect_id, read_caps, report,
    scopes,
};
use crate::voice;

impl Engine {
    /// The caps as the author wrote them: the shared lines and each work's own.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn style_caps(&self) -> Result<StyleCapsView, EngineError> {
        let state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        drop(state);
        Ok(view(&root, &self.kit))
    }

    /// Replaces the lines of one scope: a work's, or the shared ones when `work_id` is none. The
    /// lines are checked first, and the file changes only when they all make sense.
    ///
    /// # Errors
    /// When a line is not a cap, the work is not there or the file cannot be written.
    pub fn edit_style_caps(
        &self,
        work_id: Option<&str>,
        text: &str,
    ) -> Result<StyleCapsView, EngineError> {
        parse_caps(text).map_err(EngineError::Invalid)?;
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let scope = match work_id {
            Some(id) => Some(state.work(id)?),
            None => None,
        };
        write_scope(&mut state.store, &root, scope.as_deref(), text)?;
        drop(state);
        Ok(view(&root, &self.kit))
    }

    /// What a saved part says against the caps of its work, its dialect and what the work repeats.
    ///
    /// # Errors
    /// When the work or the branch is not there.
    pub fn style_report(&self, work_id: &str, branch_id: &str) -> Result<StyleReport, EngineError> {
        let work = self.work(work_id)?;
        let root = lock(&self.state).root()?.to_path_buf();
        let names = self.root_names(&work)?;
        report(
            &root,
            &work,
            self.kit_for(&work),
            names.entries(),
            branch_id,
        )
    }
}

fn view(root: &Path, kit: &vivarium_core::Kit) -> StyleCapsView {
    let file = read_caps(root);
    let shared = caps_in(&file, None);
    StyleCapsView {
        everywhere: scope_text(&file, None),
        works: space::works(root, kit)
            .into_iter()
            .filter_map(|summary| {
                let work = space::work_dir(root, &summary.id)?;
                let (title, folder) = scopes(&work);
                let own = scope_text(&file, Some(&[title.as_str(), folder.as_str()]));
                Some(StyleWork {
                    dialect: dialect_id(caps_of(root, &work).dialect.or(shared.dialect)),
                    id: summary.id,
                    title,
                    text: own,
                })
            })
            .collect(),
    }
}

fn write_scope(
    store: &mut Store,
    root: &Path,
    work: Option<&Path>,
    text: &str,
) -> Result<(), EngineError> {
    let space = Directory::open(root)?;
    let source = voice::read(&space, Path::new(CAPS_FILE))?.unwrap_or_else(new_caps_file);
    let next = match work {
        None => with_scope(&source, None, vivarium_core::EVERYWHERE, text),
        Some(work) => {
            let (title, folder) = scopes(work);
            with_scope(
                &source,
                Some(&[title.as_str(), folder.as_str()]),
                &title,
                text,
            )
        }
    };
    if next == source {
        return Ok(());
    }
    voice::ensure_index(store, &space)?;
    voice::put_from(store, &space, Path::new(CAPS_FILE), &next, &source)
}
