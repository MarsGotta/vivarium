//! The files of parts that cannot be read: the tree leaves them out, so Métricas looks for them in the folders of the work.

use std::collections::BTreeSet;
use std::path::Path;

use super::BoardPart;
use crate::store::Directory;
use crate::tree::Node;

/// The text files beside the branches that are not in the tree and will not be read as text.
pub(crate) fn unreadable(work: &Directory, nodes: &[Node]) -> Vec<BoardPart> {
    let known: BTreeSet<&str> = nodes.iter().map(|node| node.id.as_str()).collect();
    let folders = std::iter::once(("branches", "")).chain(nodes.iter().filter_map(|node| {
        let folder = node.id.strip_suffix("/branch.md")?;
        Some((folder, node.label.as_str()))
    }));
    folders
        .flat_map(|(folder, holder)| {
            let entries = work.entries(Path::new(folder)).unwrap_or_default();
            entries
                .into_iter()
                .filter(|(_, is_dir)| !is_dir)
                .filter_map(|(name, _)| name.into_string().ok())
                .filter(|name| is_part_file(name))
                .map(move |name| (format!("{folder}/{name}"), holder.to_owned()))
        })
        .filter(|(id, _)| !known.contains(id.as_str()) && !reads(work, id))
        .map(|(id, holder)| BoardPart {
            id,
            short: String::new(),
            place: String::new(),
            name: holder,
            planned: None,
        })
        .collect()
}

fn is_part_file(name: &str) -> bool {
    !name.starts_with('.')
        && name.ends_with(".md")
        && !matches!(name, "branch.md" | "index.md" | "log.md")
}

fn reads(work: &Directory, id: &str) -> bool {
    work.read(Path::new(id))
        .is_ok_and(|bytes| std::str::from_utf8(&bytes).is_ok())
}
