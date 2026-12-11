use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use vivarium_core::{RootHeader, split};

use super::{OpenRoot, catalogue, summary, unreadable};
use crate::EngineError;
use crate::engine::refused;
use crate::payload::{RootSummary, RootType};
use crate::store::{self, Directory, Store};

pub(crate) fn reorder(
    store: &mut Store,
    work: &Directory,
    types: &[RootType],
    open: Option<&mut OpenRoot>,
    order: &[(String, String)],
) -> Result<Vec<RootSummary>, EngineError> {
    let roots = catalogue(work.path(), types)?.roots;
    let mut changes = plan(work, &roots, order)?;
    if let Some(editor) = &open {
        let is_open = |change: &OrderChange<'_>| editor.matches(work.path(), &change.root.id);
        if changes
            .iter()
            .any(|change| is_open(change) && editor.revision != change.root.revision)
        {
            return Err(EngineError::ExternalEditConflict);
        }
        // Keep the open editor's revision current if a sibling's write is refused.
        changes.sort_by_key(is_open);
    }
    let mut open = open;
    let mut updated = Vec::new();
    for change in changes {
        let editor = open
            .as_deref_mut()
            .filter(|editor| editor.matches(work.path(), &change.root.id));
        updated.push(change.apply(store, work, types, editor)?);
    }
    Ok(updated)
}

fn plan<'a>(
    work: &Directory,
    roots: &'a [RootSummary],
    order: &[(String, String)],
) -> Result<Vec<OrderChange<'a>>, EngineError> {
    let siblings = siblings(roots, order)?;
    order
        .iter()
        .enumerate()
        .filter_map(|(index, (id, _))| {
            let at = u32::try_from(index).ok()?.checked_add(1)?;
            let root = siblings.get(id.as_str())?;
            (root.order != Some(at)).then(|| change(work, root, at))
        })
        .collect()
}

fn siblings<'a>(
    roots: &'a [RootSummary],
    order: &[(String, String)],
) -> Result<BTreeMap<&'a str, &'a RootSummary>, EngineError> {
    let first = order
        .first()
        .and_then(|(id, _)| roots.iter().find(|root| &root.id == id))
        .ok_or(EngineError::ExternalEditConflict)?;
    let siblings: BTreeMap<_, _> = roots
        .iter()
        .filter(|root| {
            !root.malformed && root.type_id == first.type_id && root.group_id == first.group_id
        })
        .map(|root| (root.id.as_str(), root))
        .collect();
    let ids: BTreeSet<_> = order.iter().map(|(id, _)| id.as_str()).collect();
    if ids.len() != order.len()
        || ids.len() != siblings.len()
        || order.iter().any(|(id, base)| {
            siblings
                .get(id.as_str())
                .is_none_or(|root| &root.revision != base)
        })
    {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok(siblings)
}

struct OrderChange<'a> {
    root: &'a RootSummary,
    source: String,
}

impl OrderChange<'_> {
    fn apply(
        self,
        store: &mut Store,
        work: &Directory,
        types: &[RootType],
        editor: Option<&mut OpenRoot>,
    ) -> Result<RootSummary, EngineError> {
        store
            .write_inside(
                work,
                Path::new(&self.root.id),
                self.source.as_bytes(),
                &self.root.revision,
            )
            .map_err(refused)?;
        let revision = store::hash(self.source.as_bytes());
        let front = split(&self.source).front;
        if let Some(editor) = editor {
            editor.document = editor.document.clone().with_front(front);
            editor.revision.clone_from(&revision);
        }
        Ok(summary(
            &self.root.id,
            RootHeader::read(front).as_ref(),
            types,
            revision,
        ))
    }
}

fn change<'a>(
    work: &Directory,
    root: &'a RootSummary,
    at: u32,
) -> Result<OrderChange<'a>, EngineError> {
    let bytes = work.read(Path::new(&root.id))?;
    if store::hash(&bytes) != root.revision {
        return Err(EngineError::ExternalEditConflict);
    }
    let source = std::str::from_utf8(&bytes).map_err(std::io::Error::other)?;
    let parts = split(source);
    let front = RootHeader::read(parts.front)
        .and_then(|header| header.with_order(at))
        .ok_or_else(unreadable)?;
    let source = format!("{}{front}{}", parts.bom, parts.body);
    Ok(OrderChange { root, source })
}
