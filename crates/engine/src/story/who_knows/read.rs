//! The crosses of the table, read from the secrets' entries.

use std::path::Path;

use vivarium_core::{Kit, RootHeader, facts, split};

use super::types::{KnowsCell, KnowsMoment, KnowsPerson, KnowsSecret, KnowsState, LaterKnows};
use crate::kit::payload::RootType;
use crate::roots::additions::Entry;
use crate::roots::knowers::{self, ALWAYS, KNOWN_BY};
use crate::roots::payload::RootSummary;
use crate::roots::{self, RootSource};
use crate::store::Directory;
use crate::tree::{self, Locations, Node};

/// What the reading needs from the work.
pub(crate) struct Study<'a> {
    pub(crate) work: &'a Directory,
    pub(crate) nodes: &'a [Node],
    pub(crate) kit: &'a Kit,
    pub(crate) types: &'a [RootType],
    pub(crate) knower_types: &'a [String],
    /// The roots that can be listed, in the order the lateral shows them.
    pub(crate) roots: &'a [RootSummary],
    pub(crate) log: &'a [Entry],
    /// Where the parts the secrets name are now.
    pub(crate) moves: &'a Locations,
}

pub(crate) struct Read {
    pub(crate) moments: Vec<KnowsMoment>,
    pub(crate) moment: Option<String>,
    pub(crate) people: Vec<KnowsPerson>,
    pub(crate) secrets: Vec<KnowsSecret>,
}

/// One entry of a secret, placed in the work.
struct Placed {
    who: String,
    /// The position of the part it says since; none from the start.
    at: Option<usize>,
    suspects: bool,
}

impl Study<'_> {
    fn position(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|node| node.id == id)
    }

    /// The last branch inside the one at `top`, itself when it holds none.
    fn last_inside(&self, top: usize) -> usize {
        let inside = |mut at: usize| {
            while at != top {
                let Some(parent) = self.nodes[at].parent else {
                    return false;
                };
                at = parent;
            }
            true
        };
        (top..self.nodes.len())
            .rev()
            .find(|at| inside(*at))
            .unwrap_or(top)
    }

    fn moments(&self) -> Vec<KnowsMoment> {
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| self.kit.is_publishable(&node.level.id))
            .map(|(at, node)| {
                let mut top = at;
                while let Some(parent) = self.nodes[top].parent {
                    top = parent;
                }
                KnowsMoment {
                    id: node.id.clone(),
                    label: tree::short_label(self.nodes, at),
                    group_id: self.nodes[top].id.clone(),
                    group: self.nodes[top].number.map_or_else(
                        || self.nodes[top].label.clone(),
                        |number| number.to_string(),
                    ),
                    published: node.firm,
                }
            })
            .collect()
    }

    fn entries(&self, secret: &RootSource, header: &RootHeader<'_>) -> Vec<Placed> {
        knowers::entries(header, KNOWN_BY)
            .into_iter()
            .filter_map(|line| {
                let who = roots::reference_path(&secret.id, line.who)?
                    .to_str()?
                    .to_owned();
                let since = line.since?.split('#').next().unwrap_or_default();
                let at = match since {
                    ALWAYS => None,
                    path => Some(self.position(&roots::linked_now(self.moves, &secret.id, path)?)?),
                };
                Some(Placed {
                    who,
                    at,
                    suspects: line.suspects,
                })
            })
            .collect()
    }

    fn published(&self, at: Option<usize>, root_draft: bool) -> bool {
        at.map_or(!root_draft, |at| self.nodes[at].firm)
    }

    /// The sentence the secret keeps for who learnt it in that part.
    fn sentence(&self, secret: &RootSource, who: &str, since: &str) -> Option<String> {
        sentence((self.log, self.moves), secret, who, since)
    }
}

/// The sentence the root keeps for who learnt it in the part `since`.
pub(crate) fn sentence(
    (log, moves): (&[Entry], &Locations),
    secret: &RootSource,
    who: &str,
    since: &str,
) -> Option<String> {
    let logged = log.iter().rev().find(|entry| {
        entry.root == secret.id
            && entry.who.as_deref() == Some(who)
            && entry.since.as_deref() == Some(since)
    });
    if let Some(entry) = logged
        && secret.source.contains(&entry.saved)
    {
        return Some(entry.saved.clone());
    }
    let from_there =
        |href: &str| roots::linked_now(moves, &secret.id, href).is_some_and(|path| path == since);
    facts(&secret.source)
        .into_iter()
        .find(|fact| fact.link.as_ref().is_some_and(|(_, href)| from_there(href)))
        .map(|fact| fact.text)
}

impl Study<'_> {
    fn cell(
        &self,
        secret: &RootSource,
        entries: &[Placed],
        who: &str,
        (through, drafts, root_draft): (usize, bool, bool),
    ) -> KnowsCell {
        let mine = || entries.iter().filter(|entry| entry.who == who);
        let now = mine()
            .filter(|entry| entry.at.is_none_or(|at| at <= through))
            .filter(|entry| drafts || self.published(entry.at, root_draft));
        let winning = now.clone().min_by_key(|entry| (entry.suspects, entry.at));
        let later = mine()
            .filter(|entry| entry.at.is_some_and(|at| at > through))
            .filter(|entry| !self.published(entry.at, root_draft))
            .min_by_key(|entry| entry.at)
            .and_then(|entry| {
                Some(LaterKnows {
                    label: tree::short_label(self.nodes, entry.at?),
                    suspects: entry.suspects,
                })
            });
        let since_id = winning.and_then(|entry| entry.at.map(|at| self.nodes[at].id.clone()));
        KnowsCell {
            who: who.to_owned(),
            state: winning.map_or(KnowsState::Unaware, |entry| {
                if entry.suspects {
                    KnowsState::Suspects
                } else {
                    KnowsState::Knows
                }
            }),
            since: winning.and_then(|entry| entry.at.map(|at| tree::short_label(self.nodes, at))),
            draft: winning.is_some_and(|entry| !self.published(entry.at, root_draft)),
            sentence: since_id
                .as_deref()
                .and_then(|since| self.sentence(secret, who, since)),
            since_id,
            later,
        }
    }
}

/// The first words of a root's text, without headings, marks and footnotes.
fn summary(source: &str) -> String {
    let body = split(source).body;
    let line = body
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with(['#', '[', '>', '|', '!', '-', '*']));
    let mut text = line.unwrap_or_default().to_owned();
    while let Some(at) = text.find("[^") {
        let end = text[at..].find(']').map_or(text.len(), |end| at + end + 1);
        text.replace_range(at..end, "");
    }
    text
}

/// The roots that keep who knows them: the types with that list, and any root that has entries.
fn secrets(study: &Study<'_>) -> Vec<RootSource> {
    let holds = |kind: &str| {
        study
            .types
            .iter()
            .any(|one| one.id == kind && one.fields.iter().any(|field| field.key == KNOWN_BY))
    };
    let mut found: Vec<RootSource> = roots::root_sources(study.work)
        .into_iter()
        .filter(|root| {
            study.roots.iter().any(|listed| {
                listed.id == root.id
                    && (holds(&listed.type_id)
                        || RootHeader::read(split(root.seen()).front)
                            .is_some_and(|header| !knowers::entries(&header, KNOWN_BY).is_empty()))
            })
        })
        .collect();
    found.sort_by_key(|root| study.roots.iter().position(|listed| listed.id == root.id));
    found
}

/// The people the columns stand for: the kit's kinds, and whoever a secret names.
fn people(study: &Study<'_>, named: &[String]) -> Vec<KnowsPerson> {
    study
        .roots
        .iter()
        .filter(|root| study.knower_types.contains(&root.type_id) || named.contains(&root.id))
        .map(|root| KnowsPerson {
            id: root.id.clone(),
            name: root.name.clone(),
        })
        .collect()
}

/// The part the view stands at the end of: the one asked for (the last one inside, for a branch that holds others), or
/// the last one that has words.
fn chosen(study: &Study<'_>, moments: &[KnowsMoment], through: Option<&str>) -> Option<usize> {
    if let Some(at) = through.and_then(|id| study.position(id)) {
        return Some(study.last_inside(at));
    }
    let written = |id: &str| {
        study
            .work
            .read(Path::new(id))
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .is_some_and(|text| !split(&text).body.trim().is_empty())
    };
    moments
        .iter()
        .rev()
        .find(|moment| written(&moment.id))
        .or_else(|| moments.last())
        .and_then(|moment| study.position(&moment.id))
}

pub(crate) fn read(study: &Study<'_>, through: Option<&str>, drafts: bool) -> Read {
    let moments = study.moments();
    let at = chosen(study, &moments, through);
    let found: Vec<(RootSource, Vec<Placed>, bool)> = secrets(study)
        .into_iter()
        .map(|secret| {
            let header = RootHeader::read(split(secret.seen()).front);
            let entries = header
                .as_ref()
                .map_or_else(Vec::new, |header| study.entries(&secret, header));
            let draft = header.is_some_and(|header| header.status() == "draft");
            (secret, entries, draft)
        })
        .collect();
    let named: Vec<String> = found
        .iter()
        .flat_map(|(_, entries, _)| entries.iter().map(|entry| entry.who.clone()))
        .collect();
    let people = people(study, &named);
    let through = at.unwrap_or(usize::MAX);
    let secrets = found
        .iter()
        .map(|(secret, entries, draft)| KnowsSecret {
            id: secret.id.clone(),
            name: secret.name.clone(),
            summary: summary(&secret.source),
            cells: people
                .iter()
                .map(|person| study.cell(secret, entries, &person.id, (through, drafts, *draft)))
                .collect(),
        })
        .collect();
    Read {
        moment: at.map(|at| study.nodes[at].id.clone()),
        moments,
        people,
        secrets,
    }
}
