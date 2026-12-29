//! Dates for the chronology: the days an episode's plan says in its bold «Cuándo.» sentence, and the parts and events
//! that take them. Nothing is worked out beyond what the author wrote.

use std::path::Path;

use super::timeline::{Timeline, TimelineEpisode};
use crate::store::Directory;
use crate::tree::Node;

/// The outline as the timeline reads it: its text, and its blocks with the branch each one's section is about, as the
/// Escaleta's view recognises it.
struct Outline {
    text: String,
    document: vivarium_core::Document,
    blocks: Vec<vivarium_core::ViewBlock>,
    sections: Vec<Option<usize>>,
}

impl Outline {
    fn read(text: String, nodes: &[Node]) -> Self {
        let document = vivarium_core::Document::parse(text.clone());
        let blocks = vivarium_core::view_blocks(
            &document,
            &vivarium_core::ViewWords::default(),
            &vivarium_core::MentionNames::default(),
        );
        let sections = vivarium_core::outline_sections(&blocks, &crate::tree::outline_known(nodes));
        Self {
            text,
            document,
            blocks,
            sections,
        }
    }

    /// The «Cuándo.» in the outline's section about the branch at `at`: the section a heading that names it opens
    /// («Episodio 4», «8 (II)», «Lo que pasa en el episodio 4: …»).
    fn when_in_section(&self, at: usize) -> Option<String> {
        self.blocks
            .iter()
            .zip(&self.sections)
            .filter(|(block, section)| {
                **section == Some(at) && block.shape == vivarium_core::Shape::Paragraph
            })
            .filter_map(|(block, _)| self.document.blocks().get(block.index))
            .find_map(|block| vivarium_core::when_line(self.document.text_of(block)))
            .map(str::to_owned)
    }
}

/// The «Cuándo.» of a branch: the one in its own text, or else the one the outline says in the section its headings
/// name it for, or, when the outline's headings are no recognised name of it, under the first heading that holds its
/// label.
fn when_of(directory: &Directory, outline: &Outline, nodes: &[Node], at: usize) -> Option<String> {
    let node = &nodes[at];
    let own = directory
        .read(Path::new(&node.id))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|text| {
            vivarium_core::when_line(vivarium_core::split(&text).body).map(str::to_owned)
        });
    own.or_else(|| outline.when_in_section(at))
        .or_else(|| outline_when(&outline.text, &node.label))
}

/// The «Cuándo.» under the first heading of the outline that holds the label.
fn outline_when(outline: &str, label: &str) -> Option<String> {
    let label = label.to_lowercase();
    let mut at = 0;
    let mut under = None;
    for line in outline.split_inclusive('\n') {
        if line.starts_with('#') {
            if under.is_some() {
                break;
            }
            if line.to_lowercase().contains(&label) {
                under = Some(at + line.len());
            }
        }
        at += line.len();
    }
    let start = under?;
    let end = outline[start..]
        .find("\n#")
        .map_or(outline.len(), |end| start + end);
    vivarium_core::when_line(&outline[start..end]).map(str::to_owned)
}

/// The label of the first branch whose «Cuándo.» says a day, or that has a scene saying when, as the chronology reads them:
/// what gives that view something to show when no root has a date of its own.
pub(crate) fn first_dated(
    directory: &Directory,
    nodes: &[Node],
    months: &[String],
) -> Option<String> {
    let outline = Outline::read(outline_text(directory), nodes);
    (0..nodes.len())
        .find(|&at| {
            when_of(directory, &outline, nodes, at)
                .is_some_and(|said| !vivarium_core::story_days(&said, months, None).is_empty())
                || has_dated_scene(directory, &nodes[at])
        })
        .map(|at| nodes[at].label.clone())
}

/// Whether some scene of the branch's text says when it happens. The text is read as scenes only when it could.
fn has_dated_scene(directory: &Directory, node: &Node) -> bool {
    directory
        .read(Path::new(&node.id))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .filter(|text| text.contains("when:"))
        .is_some_and(|text| {
            vivarium_core::Document::parse(text)
                .scenes()
                .iter()
                .any(|scene| scene.meta.when.is_some())
        })
}

fn outline_text(directory: &Directory) -> String {
    directory
        .read(Path::new("outline.md"))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default()
}

/// The episodes dated so far, in reading order, with the branch each one is.
struct Dated {
    episodes: Vec<(usize, TimelineEpisode)>,
}

impl Dated {
    /// The last day the episodes read so far say: what a day written without its year is read after.
    fn last_day(&self) -> Option<&str> {
        self.episodes
            .last()
            .map(|(_, episode)| episode.to.as_deref().unwrap_or(&episode.from))
    }
}

/// The episode that dates a part: its own branch or the nearest one above it that says a «Cuándo.», added to `dated` once.
fn episode_of(
    directory: &Directory,
    outline: &Outline,
    nodes: &[Node],
    start: usize,
    months: &[String],
    dated: &mut Dated,
) -> Option<usize> {
    let mut at = start;
    loop {
        if let Some(found) = dated.episodes.iter().position(|(node, _)| *node == at) {
            return Some(found);
        }
        let days = when_of(directory, outline, nodes, at)
            .map(|said| vivarium_core::story_days(&said, months, dated.last_day()))
            .unwrap_or_default();
        if let Some(from) = days.first() {
            let to = (days.len() > 1).then(|| days[days.len() - 1].clone());
            dated.episodes.push((
                at,
                TimelineEpisode {
                    label: nodes[at].label.clone(),
                    from: from.clone(),
                    to,
                },
            ));
            return Some(dated.episodes.len() - 1);
        }
        at = nodes[at].parent?;
    }
}

/// Gives the parts their episodes and the events a day, from what the plans say.
pub(super) fn date(
    timeline: &mut Timeline,
    directory: &Directory,
    nodes: &[Node],
    months: &[String],
) {
    let outline = Outline::read(outline_text(directory), nodes);
    let mut dated = Dated {
        episodes: Vec::new(),
    };
    for part in &mut timeline.parts {
        if let Some(at) = nodes.iter().position(|node| node.id == part.id) {
            part.episode = episode_of(directory, &outline, nodes, at, months, &mut dated);
        }
    }
    timeline.episodes = dated
        .episodes
        .into_iter()
        .map(|(_, episode)| episode)
        .collect();
    for event in &mut timeline.events {
        let context = event
            .told_in
            .first()
            .and_then(|at| timeline.parts.get(*at))
            .and_then(|part| part.episode)
            .or_else(|| (!timeline.episodes.is_empty()).then_some(0))
            .and_then(|episode| timeline.episodes.get(episode))
            .map(|episode| episode.from.clone());
        let own = event.when.as_deref().and_then(|words| {
            vivarium_core::story_days(words, months, context.as_deref())
                .into_iter()
                .next()
        });
        let told = event
            .told_in
            .first()
            .and_then(|at| timeline.parts.get(*at))
            .and_then(|part| part.episode)
            .and_then(|episode| timeline.episodes.get(episode))
            .map(|episode| episode.from.clone());
        event.day = own.or_else(|| event.order.is_none().then_some(told).flatten());
    }
}
