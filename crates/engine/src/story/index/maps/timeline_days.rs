//! Dates for the chronology: the days an episode's plan says in its bold «Cuándo.» sentence, and the parts and events
//! that take them. Nothing is worked out beyond what the author wrote.

use std::path::Path;

use super::timeline::{Timeline, TimelineEpisode};
use crate::store::Directory;
use crate::tree::opened::OpenedWork;
use crate::tree::{self, Node};

/// The outline as the timeline reads it: its text, and its blocks with the branch each one's section is about, as the
/// Escaleta's view recognises it.
struct Outline {
    text: String,
    document: vivarium_core::Document,
    blocks: Vec<vivarium_core::ViewBlock>,
    sections: Vec<Option<usize>>,
    /// The kit's word for the line that says when.
    word: String,
}

impl Outline {
    fn read(text: String, nodes: &[Node], words: &vivarium_core::ViewWords) -> Self {
        let document = vivarium_core::Document::parse(text.clone());
        let blocks = vivarium_core::view_blocks(
            &document,
            &vivarium_core::ViewWords::default(),
            &vivarium_core::MentionNames::default(),
        );
        let sections = vivarium_core::outline_sections(&blocks, &tree::outline_known(nodes));
        Self {
            text,
            document,
            blocks,
            sections,
            word: words.outline.when_word().to_owned(),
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
            .find_map(|block| vivarium_core::when_line(self.document.text_of(block), &self.word))
            .map(str::to_owned)
    }
}

/// The «Cuándo.» of a branch: the one in its own text, or else the one the outline says in the section its headings
/// name it for, or, when the outline's headings are no recognised name of it, under the first heading that holds its
/// label.
/// `source` is what the branch's file holds, when it can be read.
fn when_of(source: Option<&str>, outline: &Outline, nodes: &[Node], at: usize) -> Option<String> {
    let node = &nodes[at];
    let own = source.and_then(|text| {
        let body = vivarium_core::split(text).body;
        vivarium_core::when_line(body, &outline.word).map(str::to_owned)
    });
    own.or_else(|| outline.when_in_section(at))
        .or_else(|| outline_when(&outline.text, &node.label, &outline.word))
}

/// The «Cuándo.» under the first heading of the outline that holds the label, by whole words.
fn outline_when(outline: &str, label: &str, word: &str) -> Option<String> {
    let mut at = 0;
    let mut under = None;
    for line in outline.split_inclusive('\n') {
        if line.starts_with('#') {
            if under.is_some() {
                break;
            }
            if vivarium_core::alias_in_name(label, line) {
                under = Some(at + line.len());
            }
        }
        at += line.len();
    }
    let start = under?;
    let end = outline[start..]
        .find("\n#")
        .map_or(outline.len(), |end| start + end);
    vivarium_core::when_line(&outline[start..end], word).map(str::to_owned)
}

/// The label of the first branch whose «Cuándo.» says a day, or that has a scene saying when, as the chronology reads them:
/// what gives that view something to show when no root has a date of its own.
pub(crate) fn first_dated(
    directory: &Directory,
    nodes: &[Node],
    words: &vivarium_core::ViewWords,
) -> Option<String> {
    let outline = Outline::read(outline_text(directory), nodes, words);
    (0..nodes.len())
        .find(|&at| {
            let source = saved(directory, &nodes[at].id);
            when_of(source.as_deref(), &outline, nodes, at).is_some_and(|said| {
                !vivarium_core::story_days(&said, &words.months, None).is_empty()
            }) || has_dated_scene(directory, &nodes[at])
        })
        .map(|at| nodes[at].label.clone())
}

/// Whether some scene of the branch's text says when it happens. The text is read as scenes only when it could.
fn has_dated_scene(directory: &Directory, node: &Node) -> bool {
    saved(directory, &node.id)
        .filter(|text| text.contains("when:"))
        .is_some_and(|text| {
            node.document(text)
                .scenes()
                .iter()
                .any(|scene| scene.meta.when.is_some())
        })
}

fn saved(directory: &Directory, file: &str) -> Option<String> {
    let bytes = directory.read(Path::new(file)).ok()?;
    String::from_utf8(bytes).ok()
}

fn outline_text(directory: &Directory) -> String {
    saved(directory, "outline.md").unwrap_or_default()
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
    work: &OpenedWork<'_>,
    outline: &Outline,
    start: usize,
    months: &[String],
    dated: &mut Dated,
) -> Option<usize> {
    let nodes = work.nodes();
    let mut at = start;
    loop {
        if let Some(found) = dated.episodes.iter().position(|(node, _)| *node == at) {
            return Some(found);
        }
        let days = when_of(work.text(&nodes[at].id), outline, nodes, at)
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
    work: &OpenedWork<'_>,
    words: &vivarium_core::ViewWords,
) {
    let months = &words.months;
    let nodes = work.nodes();
    let outline = Outline::read(outline_text(work.directory()), nodes, words);
    let mut dated = Dated {
        episodes: Vec::new(),
    };
    for part in &mut timeline.parts {
        if let Some(at) = nodes.iter().position(|node| node.id == part.id) {
            part.episode = episode_of(work, &outline, at, months, &mut dated);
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

#[cfg(test)]
mod tests {
    use super::outline_when;

    #[test]
    fn a_heading_names_a_part_by_whole_words_so_chapter_one_never_takes_the_day_of_chapter_ten() {
        let outline = "## Capítulo 10\n\n**Cuándo.** El 10 de mayo de 1998.\n";
        assert_eq!(outline_when(outline, "Capítulo 1", "Cuándo"), None);
        assert_eq!(
            outline_when(outline, "Capítulo 10", "Cuándo").as_deref(),
            Some("El 10 de mayo de 1998.")
        );
    }
}
