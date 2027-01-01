//! The typed notes of a generated graph that the kit maps to roots, each one as the author chose it.

use vivarium_core::{Kit, front_field, heading, slug, type_of};

use crate::bring_in::migration::record::Record;
use crate::bring_in::migration::scan::{Role, Scan, graph_root};
use crate::bring_in::migration::view::BibleKind;

/// A typed note of a graph generated from the work.
#[derive(Debug, Clone)]
pub(crate) struct GraphNote {
    pub(crate) rel: String,
    pub(crate) title: String,
    pub(crate) description: String,
    /// The type its front matter gives it, which is what the author decides by.
    pub(crate) bucket: String,
    pub(crate) kind: BibleKind,
    /// The other names it answers to: the name its file has, when it is another name of the same thing,
    /// and the `alias` the author gave it.
    pub(crate) aliases: Vec<String>,
    /// The links it declares to other roots, each one «Name: label».
    pub(crate) bonds: Vec<String>,
    /// The notes it links to, relative to the folder.
    pub(crate) links: Vec<String>,
    /// Whether it is typed as an arc or sits in a folder of arcs: it is a character's arc when its title
    /// names one character.
    pub(crate) arc: bool,
}

pub(crate) fn bucket_id(bucket: &str) -> String {
    format!("graph:{}", bucket.to_lowercase())
}

pub(super) fn root_kind(root: &str) -> BibleKind {
    match root {
        "Character" => BibleKind::Character,
        "Place" => BibleKind::Place,
        "Object" => BibleKind::Object,
        "Relationship" => BibleKind::Relationship,
        "Secret" => BibleKind::Secret,
        _ => BibleKind::Reference,
    }
}

fn links_of(text: &str, rel: &str) -> Vec<String> {
    let dir: Vec<&str> = rel.split('/').collect();
    let dir = &dir[..dir.len() - 1];
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("](") {
        let after = &rest[at + 2..];
        let Some(end) = after.find(')') else { break };
        let target = after[..end].split('#').next().unwrap_or_default();
        rest = &after[end..];
        if target.is_empty() || target.contains("://") {
            continue;
        }
        let mut parts: Vec<&str> = dir.to_vec();
        for part in target.split('/') {
            match part {
                "." | "" => {}
                ".." => {
                    parts.pop();
                }
                other => parts.push(other),
            }
        }
        out.push(parts.join("/"));
    }
    out
}

/// The names a note answers to: its file's name and the aliases the author gave it, each once and none
/// that is its own title.
fn aliases_of(stem: Option<String>, labelled: &[String], title: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in stem.iter().chain(labelled) {
        let said = name.to_lowercase();
        if said != title.to_lowercase() && !out.iter().any(|held| held.to_lowercase() == said) {
            out.push(name.clone());
        }
    }
    out
}

/// The notes of a generated graph the kit maps to roots, with what the author chose for each type.
pub(crate) fn graph_notes(scan: &Scan, record: &Record, kit: &Kit) -> Vec<GraphNote> {
    scan.of(Role::Graph)
        .filter_map(|found| {
            let text = found.text.as_deref()?;
            let bucket = type_of(text)?;
            let root = graph_root(text, kit)?;
            let kind = record
                .kind(&bucket_id(&bucket))
                .unwrap_or_else(|| root_kind(&root));
            let file_stem = found
                .rel
                .rsplit('/')
                .next()
                .and_then(|name| name.strip_suffix(".md"))
                .unwrap_or_default()
                .to_owned();
            let title = front_field(text, "title")
                .or_else(|| heading(text))
                .unwrap_or_else(|| file_stem.clone());
            let stem_alias =
                (slug(&file_stem) != slug(&title) && !file_stem.is_empty()).then(|| {
                    let mut chars = file_stem
                        .replace(['-', '_'], " ")
                        .chars()
                        .collect::<Vec<_>>()
                        .into_iter();
                    chars.next().map_or_else(String::new, |first| {
                        first.to_uppercase().chain(chars).collect()
                    })
                });
            let aliases = aliases_of(stem_alias, &found.labels.aliases, &title);
            Some(GraphNote {
                rel: found.rel.clone(),
                title,
                description: front_field(text, "description").unwrap_or_default(),
                bucket,
                kind,
                aliases,
                bonds: found.labels.bonds_with(&kit.bring_in.link_labels),
                links: links_of(text, &found.rel),
                arc: root == "Arc"
                    || found
                        .rel
                        .split('/')
                        .any(|part| matches!(part, "arcos" | "arcs")),
            })
        })
        .collect()
}
