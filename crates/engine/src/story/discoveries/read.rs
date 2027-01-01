//! The roots and the parts of a work, placed in positions for the core to arrange.

use std::collections::BTreeSet;
use std::path::Path;

use vivarium_core::{
    Claim, Discovered, Document, Finding, Holds, Know, Look, PropertyValue, READER, RootHeader,
    Secret, SinceAt, Telling, loose, markdown_prose, read_properties, split,
};

use super::types::{
    Discoveries, DiscoveryAhead, DiscoveryClaim, DiscoveryClue, DiscoveryGroup, DiscoveryLook,
    DiscoveryMoment, DiscoveryPart, DiscoveryPerson, DiscoverySecret, DiscoveryTrace,
    DiscoveryUnit, LookKind, MomentWhen, Stands, TraceKind,
};
use crate::roots::additions::Entry;
use crate::roots::payload::RootSummary;
use crate::roots::{self, RootSource};
use crate::story::index::Mentions;
use crate::story::metrics_aside::Aside;
use crate::story::who_knows::sentence;
use crate::tree::opened::OpenedWork;
use crate::tree::payload::NodeStatus;
use crate::tree::{self, Locations, Node};

/// The property of the templates that keeps what the author already let drop.
const CLUES: &str = "Pistas";
/// The one that says what it breaks when it is known.
const CONSEQUENCE: &str = "Qué pasa si se sabe";

/// What the reading needs from the work.
pub(crate) struct Study<'a, 'k> {
    /// The work as this reading has it: what a part holds is what the tree was read from.
    pub(crate) work: &'a OpenedWork<'k>,
    pub(crate) nodes: &'a [Node],
    /// The nodes that are parts, by their position in `nodes`.
    pub(crate) parts: &'a [usize],
    pub(crate) locations: &'a Locations,
    /// The roots that can be listed.
    pub(crate) roots: &'a [RootSummary],
    pub(crate) mentions: &'a Mentions,
    pub(crate) log: &'a [Entry],
    pub(crate) aside: &'a Aside,
    /// The part the author is writing, by its position in `nodes`.
    pub(crate) here: Option<usize>,
    pub(crate) reader_only: bool,
    /// What the work calls its first level.
    pub(crate) level: String,
}

/// The nodes the moments happen in: the publishable ones, or the texts when nothing is published.
pub(crate) fn parts_of(nodes: &[Node], publishes: impl Fn(&Node) -> bool) -> Vec<usize> {
    let publishing = nodes.iter().any(&publishes);
    nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| {
            if publishing {
                publishes(node)
            } else {
                node.dir.is_none()
            }
        })
        .map(|(at, _)| at)
        .collect()
}

fn top_of(nodes: &[Node], mut at: usize) -> usize {
    while let Some(parent) = nodes[at].parent {
        at = parent;
    }
    at
}

/// «8 (III)»: a part that is only its numeral takes its holder's number, and «3.2» says itself;
/// else as the tree names it.
pub(crate) fn label(nodes: &[Node], at: usize) -> String {
    let node = &nodes[at];
    if let Some(dotted) = node.dotted_number() {
        return dotted;
    }
    let bare = node.level.compact_label.as_deref() == Some("");
    let holder = node.parent.and_then(|parent| nodes[parent].number_text());
    match (holder, node.number, &node.title) {
        (Some(holder), Some(_), None) if bare => format!("{holder} {}", node.compact_label()),
        _ => tree::short_label(nodes, at),
    }
}

fn inside(nodes: &[Node], mut at: usize, ancestor: usize) -> bool {
    loop {
        if at == ancestor {
            return true;
        }
        let Some(parent) = nodes[at].parent else {
            return false;
        };
        at = parent;
    }
}

fn published(node: &Node) -> bool {
    node.published()
        || matches!(
            node.shown,
            Some(NodeStatus::Approved | NodeStatus::Scheduled)
        )
}

/// One root with «Quién lo sabe», as its file holds it.
struct Held {
    source: RootSource,
    values: Vec<PropertyValue>,
    consequence: Option<String>,
    clues: Vec<PropertyValue>,
    line: Option<String>,
}

fn held(source: RootSource) -> Option<Held> {
    let text = roots::turned(&source.source);
    let front = split(&text).front;
    let properties = read_properties(front);
    let values: Vec<PropertyValue> = properties
        .iter()
        .filter(|one| one.holds == Holds::WhoKnows)
        .flat_map(|one| one.values.clone())
        .filter(|value| value.who.is_some())
        .collect();
    if values.is_empty() {
        return None;
    }
    let named = |name: &str| {
        properties
            .iter()
            .find(|one| loose(&one.name) == loose(name))
    };
    let consequence = named(CONSEQUENCE)
        .and_then(|one| one.values.last())
        .map(|value| value.words().join(" "));
    let clues = named(CLUES).map_or_else(Vec::new, |one| one.values.clone());
    let line = RootHeader::read(front)
        .and_then(|header| header.text("description").map(str::to_owned))
        .filter(|line| !line.trim().is_empty());
    Some(Held {
        source,
        values,
        consequence,
        clues,
        line,
    })
}

impl Study<'_, '_> {
    /// The position among the parts of the branch a root writes as `reference`; a branch that holds
    /// others stands for its last part.
    fn position(&self, root: &str, reference: &str) -> Option<usize> {
        let path = roots::reference_path(root, reference.split('#').next().unwrap_or_default())?;
        let id = self.locations.current(path.to_str()?);
        let node = self.nodes.iter().position(|node| node.id == id)?;
        self.parts
            .iter()
            .rposition(|&part| inside(self.nodes, part, node))
    }

    /// The person a root writes as `reference`: the reader, or the path of their root.
    pub(super) fn person(root: &str, reference: &str) -> Option<String> {
        if reference == READER {
            return Some(READER.to_owned());
        }
        roots::reference_path(root, reference)?
            .to_str()
            .map(str::to_owned)
    }

    fn claim(&self, held: &Held, value: &PropertyValue) -> Option<DiscoveryClaim> {
        let root = &held.source.id;
        let who = Self::person(root, value.who.as_deref()?)?;
        let know = value.words().first().and_then(|word| Know::read(word));
        let always = know.is_some() && value.since.as_deref().is_none_or(|since| since == "always");
        let since = value
            .since
            .as_deref()
            .filter(|_| !always)
            .and_then(|since| self.position(root, since));
        let planned = value.planned.as_ref().and_then(|ahead| {
            Some(DiscoveryAhead {
                know: stands(Know::read(&ahead.value)?),
                at: ahead
                    .within
                    .as_deref()
                    .and_then(|within| self.position(root, within))
                    .and_then(number),
            })
        });
        let sentence = since.and_then(|since| {
            let branch = &self.nodes[self.parts[since]].id;
            sentence((self.log, self.locations), &held.source, &who, branch)
        });
        Some(DiscoveryClaim {
            who,
            know: know.map(stands),
            since: since.and_then(number),
            always,
            planned,
            believes: value.believes.clone(),
            sentence,
        })
    }

    /// Whether the `since` of a value points at a part that is not there.
    fn since_at(&self, claim: &DiscoveryClaim) -> SinceAt {
        match claim.since {
            Some(at) => SinceAt::At(at as usize),
            None if claim.always => SinceAt::Always,
            None if claim.know.is_some() => SinceAt::Gone,
            None => SinceAt::Always,
        }
    }

    fn arranged(&self, held: &Held, claims: &[DiscoveryClaim], named: Vec<usize>) -> Secret {
        let was = |who: &str| {
            held.values
                .iter()
                .filter(|value| {
                    value
                        .who
                        .as_deref()
                        .and_then(|written| Self::person(&held.source.id, written))
                        .as_deref()
                        == Some(who)
                })
                .find_map(|value| value.planned.as_ref()?.was.clone())
        };
        Secret {
            claims: claims
                .iter()
                .map(|claim| Claim {
                    who: claim.who.clone(),
                    know: claim.know.map(known),
                    since: self.since_at(claim),
                    planned: claim.planned.as_ref().map(|ahead| vivarium_core::Ahead {
                        know: known(ahead.know),
                        at: ahead.at.map(|at| at as usize),
                        was: was(&claim.who),
                    }),
                    believes: claim.believes.clone(),
                })
                .collect(),
            named,
        }
    }

    /// Where each part's text names each root.
    fn named(&self) -> Vec<BTreeSet<String>> {
        self.parts
            .iter()
            .map(|&node| {
                let node = &self.nodes[node];
                self.work.text(&node.id).map_or_else(BTreeSet::new, |text| {
                    let document = node.document(text.to_owned());
                    self.mentions.mentioned_in(&node.id, &document)
                })
            })
            .collect()
    }

    /// The sentence of the part that names the root, or none.
    fn saying(&self, at: usize, root: &str) -> String {
        let id = &self.nodes[self.parts[at]].id;
        let source = self.work.text(id).unwrap_or_default();
        let prose = markdown_prose(split(source).body);
        let names = |sentence: &&str| {
            let document = Document::parse((*sentence).to_owned());
            self.mentions.mentioned_in(id, &document).contains(root)
        };
        sentences(&prose).find(names).unwrap_or_default().to_owned()
    }

    /// Where it is named before it is explained, where it is explained and where it is used.
    fn traced(&self, secret: &DiscoverySecret, named: &[usize]) -> Vec<DiscoveryTrace> {
        let reader = secret
            .claims
            .iter()
            .find(|claim| claim.who == READER && claim.know == Some(Stands::Knows));
        let explained = reader.and_then(|claim| claim.since).map(|at| at as usize);
        let trace = |kind, at: usize, sentence: Option<String>| {
            Some(DiscoveryTrace {
                kind,
                at: number(at)?,
                sentence: sentence.unwrap_or_else(|| self.saying(at, &secret.id)),
            })
        };
        let early = named
            .first()
            .filter(|&&first| explained.is_none_or(|at| first < at));
        let used = explained.and_then(|at| named.iter().find(|&&later| later > at));
        let said = reader.and_then(|claim| claim.sentence.clone());
        [
            early.and_then(|&at| trace(TraceKind::Named, at, None)),
            explained.and_then(|at| trace(TraceKind::Explained, at, said)),
            used.and_then(|&at| trace(TraceKind::Used, at, None)),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// What the work calls what its parts are.
    fn unit(&self) -> DiscoveryUnit {
        let level = self.parts.first().map(|&node| &self.nodes[node].level);
        level.map_or_else(DiscoveryUnit::default, |level| DiscoveryUnit {
            noun: level.noun.clone(),
            feminine: level.gender == vivarium_core::Gender::Feminine,
        })
    }

    fn secret_view(&self, held: &Held, claims: Vec<DiscoveryClaim>) -> DiscoverySecret {
        let root = &held.source.id;
        DiscoverySecret {
            id: root.clone(),
            name: held.source.name.clone(),
            line: held.line.clone(),
            consequence: held.consequence.clone().filter(|said| !said.is_empty()),
            clues: held
                .clues
                .iter()
                .flat_map(|value| {
                    let part = value
                        .since
                        .as_deref()
                        .and_then(|since| self.position(root, since))
                        .and_then(number);
                    value
                        .words()
                        .into_iter()
                        .map(move |text| DiscoveryClue { part, text })
                })
                .filter(|clue| !clue.text.trim().is_empty())
                .collect(),
            claims,
            unnamed: None,
            named: None,
            trail: Vec::new(),
            open: false,
        }
    }

    fn roots_held(&self) -> Vec<Held> {
        let listed = |id: &str| self.roots.iter().position(|root| root.id == id);
        let mut found: Vec<Held> = roots::root_sources(self.work.directory())
            .into_iter()
            .filter(|source| listed(&source.id).is_some())
            .filter_map(held)
            .collect();
        found.sort_by_key(|held| listed(&held.source.id));
        found
    }

    fn people(&self, secrets: &[DiscoverySecret]) -> Vec<DiscoveryPerson> {
        let mut found: Vec<DiscoveryPerson> = Vec::new();
        for claim in secrets.iter().flat_map(|secret| &secret.claims) {
            if claim.who == READER || found.iter().any(|one| one.id == claim.who) {
                continue;
            }
            let name = self
                .roots
                .iter()
                .find(|root| root.id == claim.who)
                .map_or_else(
                    || {
                        Path::new(&claim.who)
                            .file_stem()
                            .map(|stem| stem.to_string_lossy().into_owned())
                            .unwrap_or_default()
                    },
                    |root| root.name.clone(),
                );
            found.push(DiscoveryPerson {
                id: claim.who.clone(),
                name,
            });
        }
        found
    }

    fn parts_view(&self, groups: &[usize]) -> Vec<DiscoveryPart> {
        self.parts
            .iter()
            .map(|&node| DiscoveryPart {
                id: self.nodes[node].id.clone(),
                label: label(self.nodes, node),
                group: groups
                    .iter()
                    .position(|&top| top == top_of(self.nodes, node))
                    .and_then(number)
                    .unwrap_or_default(),
                published: published(&self.nodes[node]),
            })
            .collect()
    }

    fn group_view(&self, top: usize) -> DiscoveryGroup {
        let node = &self.nodes[top];
        DiscoveryGroup {
            label: node
                .number
                .map_or_else(|| node.label.clone(), |number| number.to_string()),
            title: node.title.clone(),
            name: node.label.clone(),
        }
    }

    /// Where the parts stand, for the core.
    fn arrange(&self, parts: &[DiscoveryPart], secrets: &[Secret]) -> Discovered {
        let published: Vec<bool> = parts.iter().map(|part| part.published).collect();
        let group: Vec<usize> = parts.iter().map(|part| part.group as usize).collect();
        let here = self
            .here
            .and_then(|node| self.parts.iter().position(|&part| part == node));
        Telling {
            published: &published,
            group: &group,
            here,
            reader_only: self.reader_only,
        }
        .read(secrets)
    }
}

fn number(value: usize) -> Option<u32> {
    u32::try_from(value).ok()
}

fn stands(know: Know) -> Stands {
    match know {
        Know::Suspects => Stands::Suspects,
        Know::Knows => Stands::Knows,
    }
}

pub(super) fn known(stands: Stands) -> Know {
    match stands {
        Stands::Suspects => Know::Suspects,
        Stands::Knows => Know::Knows,
    }
}

fn moment(found: Finding) -> DiscoveryMoment {
    DiscoveryMoment {
        secret: number(found.secret).unwrap_or_default(),
        who: found.who,
        know: stands(found.know),
        at: found.at.and_then(number),
        pending: found.pending,
        when: match found.when {
            vivarium_core::Due::Past => MomentWhen::Past,
            vivarium_core::Due::Now => MomentWhen::Now,
            vivarium_core::Due::Coming => MomentWhen::Coming,
            vivarium_core::Due::Undecided => MomentWhen::Undecided,
        },
        was: found.was,
    }
}

/// A thing to look at, in the pieces its row is made of.
type Taken = (LookKind, usize, Option<String>, Know, usize, Option<usize>);

fn taken(found: Look) -> Taken {
    match found {
        Look::KnowsFirst {
            secret,
            who,
            knows,
            suspects,
        } => (
            LookKind::KnowsFirst,
            secret,
            Some(who),
            Know::Knows,
            knows,
            Some(suspects),
        ),
        Look::NamedFirst {
            secret,
            named,
            explained,
        } => (
            LookKind::NamedFirst,
            secret,
            None,
            Know::Knows,
            named,
            Some(explained),
        ),
        Look::Published {
            secret,
            who,
            know,
            at,
        } => (LookKind::Published, secret, Some(who), know, at, None),
    }
}

impl Study<'_, '_> {
    fn look(&self, secrets: &[DiscoverySecret], found: Look) -> Option<DiscoveryLook> {
        let part = |at: usize| self.nodes[self.parts[at]].id.clone();
        let (kind, secret, who, know, at, other) = taken(found);
        let root = &secrets.get(secret)?.id;
        let tag = match kind {
            LookKind::KnowsFirst => "knows-first",
            LookKind::NamedFirst => "named-first",
            LookKind::Published => "published",
        };
        let key = format!(
            "discovery:{tag}:{root}:{}",
            who.as_deref().unwrap_or_default()
        );
        let fact = [Some(part(at)), other.map(part)]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        (!self.aside.answered(&key, &fact)).then(|| DiscoveryLook {
            kind,
            secret: number(secret).unwrap_or_default(),
            who,
            know: stands(know),
            at: number(at).unwrap_or_default(),
            other: other.and_then(number),
            key,
            fact,
        })
    }
}

/// A bare «not yet» is something to come with no place, for whoever does not know it already.
fn wait_unplaced(claims: &mut [DiscoveryClaim]) {
    let knowing: Vec<String> = claims
        .iter()
        .filter(|claim| claim.know == Some(Stands::Knows))
        .map(|claim| claim.who.clone())
        .collect();
    for claim in claims {
        if claim.know.is_none() && claim.planned.is_none() && !knowing.contains(&claim.who) {
            claim.planned = Some(DiscoveryAhead {
                know: Stands::Knows,
                at: None,
            });
        }
    }
}

/// The sentences of a text.
fn sentences(prose: &str) -> impl Iterator<Item = &str> {
    prose
        .lines()
        .flat_map(|line| line.split_inclusive(['.', '!', '?', '…']))
        .map(str::trim)
        .filter(|sentence| !sentence.is_empty())
}

/// Each root that keeps who knows it, as the views show it and as the moments are worked out.
fn gathered(study: &Study<'_, '_>) -> (Vec<DiscoverySecret>, Vec<Secret>) {
    let held = study.roots_held();
    let mentioned = study.named();
    let mut secrets = Vec::new();
    let mut arranged = Vec::new();
    for one in &held {
        let mut claims: Vec<DiscoveryClaim> = one
            .values
            .iter()
            .filter_map(|value| study.claim(one, value))
            .collect();
        wait_unplaced(&mut claims);
        let named = mentioned
            .iter()
            .enumerate()
            .filter(|(_, names)| names.contains(&one.source.id))
            .map(|(at, _)| at)
            .collect();
        arranged.push(study.arranged(one, &claims, named));
        let mut secret = study.secret_view(one, claims);
        if study.reader_only {
            secret.trail = study.traced(&secret, arranged.last().map_or(&[][..], |one| &one.named));
        }
        secrets.push(secret);
    }
    (secrets, arranged)
}

pub(crate) fn read(study: &Study<'_, '_>) -> Discoveries {
    let (mut secrets, arranged) = gathered(study);
    let mut tops: Vec<usize> = study
        .parts
        .iter()
        .map(|&node| top_of(study.nodes, node))
        .collect();
    tops.dedup();
    let parts = study.parts_view(&tops);
    let told = study.arrange(&parts, &arranged);
    for ((secret, unnamed), arranged) in secrets.iter_mut().zip(&told.unnamed).zip(&arranged) {
        secret.unnamed = unnamed.and_then(number);
        secret.open = arranged.open();
        secret.named = arranged.named.first().copied().and_then(number);
    }
    let looks = told
        .looks
        .into_iter()
        .filter_map(|found| study.look(&secrets, found))
        .collect();
    Discoveries {
        reader_only: study.reader_only,
        level: study.level.clone(),
        unit: study.unit(),
        groups: tops.iter().map(|&top| study.group_view(top)).collect(),
        here: study
            .here
            .and_then(|node| study.parts.iter().position(|&part| part == node))
            .and_then(number),
        parts,
        people: study.people(&secrets),
        moments: told.moments.into_iter().map(moment).collect(),
        looks,
        secrets,
    }
}
