//! The memories the author keeps, one per file under a layer's `memory/` folder, and the index
//! `memory.md` beside them. A memory holds only what has no other home: an agreement of work, a
//! preference that is not about voice, an open question, a path tried and dropped, a reference.

use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{field, split};

use crate::store;
use crate::team::memory::layers::{Layers, MEMORY_FOLDER};

/// Whose layer a memory belongs to.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum AgentLayer {
    /// The author space: it holds for every work.
    Space,
    /// The open work alone.
    Work,
}

/// What a memory is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum MemoryKind {
    Agreement,
    Preference,
    OpenQuestion,
    Rejected,
    Reference,
}

/// Where a memory stands: proposed to the author, accepted by her, or no longer true.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum MemoryStatus {
    Proposed,
    Accepted,
    Invalid,
}

/// One memory, as the memory panel lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MemoryEntry {
    pub layer: AgentLayer,
    /// The name of its file without the extension.
    pub slug: String,
    /// What the index calls it, or else the first line of the memory.
    pub title: String,
    pub kind: Option<MemoryKind>,
    pub status: Option<MemoryStatus>,
    pub modified: Option<String>,
}

/// One memory in full, with the hash its text had when it was read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MemoryView {
    pub layer: AgentLayer,
    pub slug: String,
    pub text: String,
    pub hash: String,
}

/// Why a memory was not served.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum MemoryError {
    #[error("a memory's name is made of lower-case letters, digits and hyphens")]
    BadName,
    #[error("there is no such memory")]
    Missing,
}

const SLUG_LIMIT: usize = 64;
const TITLE_LIMIT: usize = 90;

/// Whether `slug` is the name of one memory file: no separator, no dot, nothing hidden.
pub(crate) fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= SLUG_LIMIT
        && !slug.starts_with('-')
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

pub(crate) fn file_of(slug: &str) -> String {
    format!("{slug}.md")
}

pub(crate) fn path_of(slug: &str) -> std::path::PathBuf {
    Path::new(MEMORY_FOLDER).join(file_of(slug))
}

/// The slugs of the memories a layer holds, in order.
pub(crate) fn slugs(layers: &Layers, layer: AgentLayer) -> Vec<String> {
    let mut found: Vec<String> = layers
        .list(layer, Path::new(MEMORY_FOLDER))
        .into_iter()
        .filter(|(_, folder)| !folder)
        .filter_map(|(name, _)| name.into_string().ok())
        .filter_map(|name| name.strip_suffix(".md").map(str::to_owned))
        .filter(|slug| valid_slug(slug))
        .collect();
    found.sort();
    found
}

/// The text of one memory, from the layer asked.
pub(crate) fn text_of(
    layers: &Layers,
    layer: AgentLayer,
    slug: &str,
) -> Result<String, MemoryError> {
    if !valid_slug(slug) {
        return Err(MemoryError::BadName);
    }
    layers
        .read(layer, &path_of(slug))
        .ok()
        .flatten()
        .ok_or(MemoryError::Missing)
}

/// One memory in full.
pub(crate) fn read_memory(
    layers: &Layers,
    layer: AgentLayer,
    slug: &str,
) -> Result<MemoryView, MemoryError> {
    let text = text_of(layers, layer, slug)?;
    Ok(MemoryView {
        layer,
        slug: slug.to_owned(),
        hash: store::hash(text.as_bytes()),
        text,
    })
}

/// Every memory of both layers, the work's first.
pub(crate) fn entries(layers: &Layers) -> Vec<MemoryEntry> {
    [AgentLayer::Work, AgentLayer::Space]
        .into_iter()
        .flat_map(|layer| {
            let index = layers.text(layer, "memory.md").ok().flatten();
            slugs(layers, layer)
                .into_iter()
                .filter_map(|slug| {
                    let text = text_of(layers, layer, &slug).ok()?;
                    Some(entry(layer, slug, &text, index.as_deref()))
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

fn entry(layer: AgentLayer, slug: String, text: &str, index: Option<&str>) -> MemoryEntry {
    let parts = split(text);
    let title = index
        .and_then(|index| titled(index, &slug))
        .or_else(|| first_line(parts.body))
        .unwrap_or_else(|| slug.clone());
    MemoryEntry {
        layer,
        kind: field(parts.front, "type").and_then(|value| kind(&value)),
        status: field(parts.front, "status").and_then(|value| status(&value)),
        modified: field(parts.front, "modified"),
        title,
        slug,
    }
}

/// Whether `value` names a kind of memory.
pub(crate) fn is_kind(value: &str) -> bool {
    kind(value).is_some()
}

fn kind(value: &str) -> Option<MemoryKind> {
    Some(match value {
        "agreement" => MemoryKind::Agreement,
        "preference" => MemoryKind::Preference,
        "open-question" => MemoryKind::OpenQuestion,
        "rejected" => MemoryKind::Rejected,
        "reference" => MemoryKind::Reference,
        _ => return None,
    })
}

fn status(value: &str) -> Option<MemoryStatus> {
    Some(match value {
        "proposed" => MemoryStatus::Proposed,
        "accepted" => MemoryStatus::Accepted,
        "invalid" => MemoryStatus::Invalid,
        _ => return None,
    })
}

/// The link text the index gives the memory `slug`, in a line like `- [Title](memory/slug.md) — hook`.
pub(crate) fn titled(index: &str, slug: &str) -> Option<String> {
    let target = format!("(memory/{slug}.md)");
    index.lines().find_map(|line| {
        let at = line.find(&target)?;
        let open = line[..at].rfind('[')?;
        let close = line[..at].rfind(']')?;
        let title = line.get(open + 1..close)?.trim();
        (!title.is_empty()).then(|| clip(title))
    })
}

pub(crate) fn first_line(body: &str) -> Option<String> {
    body.lines()
        .map(|line| line.trim().trim_start_matches('#').trim())
        .find(|line| !line.is_empty())
        .map(clip)
}

pub(crate) fn clip(text: &str) -> String {
    let mut chars = text.chars();
    let mut kept: String = chars.by_ref().take(TITLE_LIMIT).collect();
    if chars.next().is_some() {
        kept.push('…');
    }
    kept
}

/// The index without the lines that link to the memory `slug`, or nothing when it had none.
pub(crate) fn index_without(index: &str, slug: &str) -> Option<String> {
    let target = format!("(memory/{slug}.md)");
    let kept: Vec<&str> = index
        .split_inclusive('\n')
        .filter(|line| !line.contains(&target))
        .collect();
    let next = kept.concat();
    (next != index).then_some(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::review::lock_at;
    use crate::store::{Directory, Store, read_mid_save};

    #[test]
    fn a_memory_name_is_one_plain_word_of_a_file() {
        for good in ["ritmo", "tres-golpes", "a1"] {
            assert!(valid_slug(good), "{good}");
        }
        for bad in [
            "",
            "../x",
            "a/b",
            "A",
            ".hidden",
            "-x",
            "x.md",
            "ñu",
            &"a".repeat(65),
        ] {
            assert!(!valid_slug(bad), "{bad}");
        }
    }

    #[test]
    fn a_memory_saved_while_they_are_listed_is_still_listed()
    -> Result<(), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        std::fs::create_dir_all(space.path().join("tidewater").join(MEMORY_FOLDER))?;
        let work = Directory::open(&space.path().join("tidewater"))?;
        let layers = Layers::open(&work)?;
        let path = path_of("ritmo");
        std::fs::write(work.path().join(&path), "Nora\n")?;

        let reader = layers.clone();
        let listed = read_mid_save(
            move || slugs(&reader, AgentLayer::Work),
            || {
                let _files = lock_at(&work)?;
                let base = store::hash(b"Nora\n");
                Store::default().write_inside(&work, &path, b"Iris\n", &base)?;
                Ok(())
            },
        )?;
        assert_eq!(listed, ["ritmo"]);
        Ok(())
    }

    #[test]
    fn the_index_names_a_memory_and_without_it_the_first_line_does() {
        let index = "- [Cuatro intervenciones](memory/revision.md) — como mucho cuatro\n- [Otra](memory/otra.md)\n";
        let body = "---\ntype: preference\nstatus: accepted\nmodified: 2026-12-12\n---\nAl revisar una parte, dime primero qué arco mueve.\n";
        let named = entry(AgentLayer::Work, "revision".to_owned(), body, Some(index));
        assert_eq!(named.title, "Cuatro intervenciones");
        assert_eq!(named.kind, Some(MemoryKind::Preference));
        assert_eq!(named.status, Some(MemoryStatus::Accepted));
        assert_eq!(named.modified.as_deref(), Some("2026-12-12"));
        let alone = entry(AgentLayer::Space, "revision".to_owned(), body, None);
        assert_eq!(
            alone.title,
            "Al revisar una parte, dime primero qué arco mueve."
        );
    }

    #[test]
    fn taking_a_memory_out_of_the_index_leaves_the_other_lines_as_they_were() {
        let index = "# Memoria\n- [A](memory/a.md) — uno\n- [B](memory/b.md)\n";
        assert_eq!(
            index_without(index, "a").as_deref(),
            Some("# Memoria\n- [B](memory/b.md)\n")
        );
        assert_eq!(index_without(index, "c"), None);
    }
}
