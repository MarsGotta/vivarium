use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use vivarium_core::{RootHeader, split};

use super::{catalogue, summary, unreadable};
use crate::base::error::EngineError;
use crate::kit::payload::RootType;
use crate::roots::payload::RootSummary;
use crate::store::{self, Directory, Store};

pub(crate) fn reorder(
    store: &mut Store,
    work: &Directory,
    types: &[RootType],
    order: &[(String, String)],
) -> Result<Vec<RootSummary>, EngineError> {
    let roots = catalogue(work.path(), types)?.roots;
    let changes = plan(work, &roots, order)?;
    changes
        .into_iter()
        .map(|change| change.apply(store, work, types))
        .collect()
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
    ) -> Result<RootSummary, EngineError> {
        store.write_inside(
            work,
            Path::new(&self.root.id),
            self.source.as_bytes(),
            &self.root.revision,
        )?;
        let revision = store::hash(self.source.as_bytes());
        Ok(summary(
            &self.root.id,
            RootHeader::read(split(&self.source).front).as_ref(),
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
