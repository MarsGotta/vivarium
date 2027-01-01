//! The author's caps (Topes) and the dialogue dialect of each work: read, edited through the store,
//! and checked against a part. Nothing here asks a model.

use std::path::Path;

use vivarium_core::{caps_in, new_caps_file, parse_caps, scope_text, with_scope};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::library::space;
use crate::store::{Directory, Store, layout};
use crate::voice;
use crate::voice::style::{
    CAPS_FILE, StyleCapsView, StyleReport, StyleWork, caps_of, dialect_id, read_caps, report,
    scopes,
};

impl Engine {
    /// The caps as the author wrote them: the shared lines and each work's own.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn style_caps(&self) -> Result<StyleCapsView, EngineError> {
        let state = self.state();
        let root = state.root()?.to_path_buf();
        drop(state);
        Ok(view(&root))
    }

    /// Replaces the lines of one scope: a work's, or the shared ones when `work_id` is none. The
    /// lines are checked first: one that makes no sense is taken only where the file already had it,
    /// typed outside the app, and otherwise nothing changes.
    ///
    /// # Errors
    /// When a line is not a cap, the work is not there or the file cannot be written.
    pub fn edit_style_caps(
        &self,
        work_id: Option<&str>,
        text: &str,
    ) -> Result<StyleCapsView, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let scope = match work_id {
            Some(id) => Some(state.work(id)?),
            None => None,
        };
        write_scope(&mut state.store, &root, scope.as_deref(), text)?;
        drop(state);
        Ok(view(&root))
    }

    /// What a saved part says against the caps of its work, its dialect and what the work repeats.
    ///
    /// # Errors
    /// When the work or the branch is not there.
    pub fn style_report(&self, work_id: &str, branch_id: &str) -> Result<StyleReport, EngineError> {
        let work = self.work(work_id)?;
        let root = self.state().root()?.to_path_buf();
        let names = self.root_names(&work)?;
        report(&root, &self.opened_work(&work)?, names.entries(), branch_id)
    }
}

fn view(root: &Path) -> StyleCapsView {
    let file = read_caps(root);
    let shared = caps_in(&file, None);
    let everywhere = scope_text(&file, None);
    StyleCapsView {
        everywhere_unread: parse_caps(&everywhere).1,
        everywhere,
        works: space::tree_folders(root)
            .filter_map(|folder| {
                let id = layout::folder_name(&folder);
                let work = layout::work_dir(root, &id)?;
                let (title, folder) = scopes(&work);
                let own = scope_text(&file, Some(&[title.as_str(), folder.as_str()]));
                Some(StyleWork {
                    dialect: dialect_id(caps_of(root, &work).dialect.or(shared.dialect)),
                    id,
                    title,
                    unread: parse_caps(&own).1,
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
    let names = work.map(scopes);
    let names = names
        .as_ref()
        .map(|(title, folder)| [title.as_str(), folder.as_str()]);
    let scope = names.as_ref().map(<[&str; 2]>::as_slice);
    refuse_unread(text, &scope_text(&source, scope))?;
    let title = scope.map_or(vivarium_core::EVERYWHERE, |names| names[0]);
    let next = with_scope(&source, scope, title, text);
    if next == source {
        return Ok(());
    }
    voice::ensure_index(store, &space)?;
    voice::put_from(store, &space, Path::new(CAPS_FILE), &next, &source)
}

/// Fails on the first line of `text` that says no cap and was not among the lines the file held.
fn refuse_unread(text: &str, held: &str) -> Result<(), EngineError> {
    let known = parse_caps(held).1;
    let new = parse_caps(text).1;
    new.into_iter()
        .find(|line| !known.contains(line))
        .map_or(Ok(()), |line| {
            Err(EngineError::Invalid(format!(
                "No entiendo la línea «{line}»."
            )))
        })
}
