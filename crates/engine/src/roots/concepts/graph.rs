//! The one-hop root context of a review passage, derived from the work's saved files.

use std::collections::BTreeSet;

use percent_encoding::percent_decode_str;
use serde::Serialize;
use vivarium_core::{MentionNames, RootHeader, markdown_links, split};

use super::{AgentRoot, agent_roots, reference_path};
use crate::store::Directory;

#[derive(Serialize)]
struct Context<'a> {
    mentions: BTreeSet<String>,
    links: Vec<Link<'a>>,
    roots: Vec<&'a AgentRoot>,
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Serialize)]
struct Link<'a> {
    from: &'a str,
    to: &'a str,
}

pub(crate) fn review_graph(work: &Directory, passage: &str) -> Option<serde_json::Value> {
    let roots = agent_roots(work);
    work.is_current()
        .then(|| serde_json::json!(context(&roots, passage)))
}

fn context<'a>(roots: &'a [AgentRoot], passage: &str) -> Context<'a> {
    let mentions = mentioned_roots(roots, passage);
    let mut links = BTreeSet::new();
    for root in roots {
        let parts = split(&root.source);
        let Some(header) = RootHeader::read(parts.front) else {
            continue;
        };
        links.extend(root_links(roots, root, &header, parts.body));
    }
    let links: Vec<_> = links
        .into_iter()
        .filter(|link| mentions.contains(link.from) || mentions.contains(link.to))
        .collect();
    let related: BTreeSet<_> = links.iter().flat_map(|link| [link.from, link.to]).collect();
    let roots = roots
        .iter()
        .filter(|root| mentions.contains(root.id.as_str()) || related.contains(root.id.as_str()))
        .collect();
    Context {
        mentions,
        links,
        roots,
    }
}

fn mentioned_roots(roots: &[AgentRoot], passage: &str) -> BTreeSet<String> {
    let names = MentionNames::new(roots.iter().flat_map(|root| {
        std::iter::once(root.name.as_str())
            .chain(root.aliases.iter().map(String::as_str))
            .map(|name| (root.id.as_str(), name))
    }));
    names
        .appearances(passage)
        .into_iter()
        .map(|hit| hit.root.to_owned())
        .collect()
}

fn root_links<'a>(
    roots: &'a [AgentRoot],
    root: &'a AgentRoot,
    header: &RootHeader<'_>,
    body: &str,
) -> impl Iterator<Item = Link<'a>> {
    header
        .field_values()
        .into_iter()
        .chain(markdown_links(body).filter_map(link_path))
        .filter_map(|path| {
            let target = reference_path(&root.id, &path)?;
            let target = target.to_str()?;
            let index = roots
                .binary_search_by(|root| root.id.as_str().cmp(target))
                .ok()?;
            let to = roots[index].id.as_str();
            (root.id != to).then_some(Link { from: &root.id, to })
        })
}

fn link_path(link: String) -> Option<String> {
    let path = link.split(['#', '?']).next()?;
    if path.contains(':') || path.starts_with("//") {
        return None;
    }
    percent_decode_str(path)
        .decode_utf8()
        .ok()
        .map(|path| path.into_owned())
}
