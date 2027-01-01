//! The work's tree as the Escaleta's views stand on it: the stations of the kit's station type in reading order, the
//! groups and units each one holds, where each unit stands and who tells it.

use std::path::Path;

use vivarium_core::{Holds, Kit, Status, split, word_count};

use super::OutlineState;
use crate::base::trouble_log::Heeded;
use crate::kit::{self, OutlineConfig};
use crate::roots;
use crate::store::Directory;
use crate::tree::{self, Node};
use crate::writing::point_of_view::Narrators;

/// The tree, read once for the views.
pub(super) struct Tree {
    pub(super) nodes: Vec<Node>,
    /// The prose of each branch, without its front matter.
    pub(super) bodies: Vec<Option<String>>,
    /// The story day each branch's front matter says it starts on.
    pub(super) starts: Vec<Option<String>>,
    pub(super) narrators: Narrators,
    /// Whether each branch is a unit: published by its type, or a text when the work publishes nothing.
    pub(super) unit: Vec<bool>,
    /// Where the author resumes.
    pub(super) resume: Option<usize>,
    /// The work comes out together: an approved text is done.
    pub(super) together: bool,
    /// Where the reader learns each root, in a work that comes out together: the root and the branch.
    pub(super) explained: Vec<(String, usize)>,
}

impl Tree {
    pub(super) fn read(work: &Path, directory: &Directory, kit: &Kit) -> Self {
        let nodes = tree::scan_open(directory, kit);
        let key = kit::scenes(kit).timeline.starts_key;
        let sources: Vec<Option<String>> = nodes
            .iter()
            .map(|node| {
                let bytes = directory.read(Path::new(&node.id)).ok()?;
                String::from_utf8(bytes).ok()
            })
            .collect();
        let starts = sources
            .iter()
            .map(|source| {
                let front = split(source.as_deref()?).front;
                vivarium_core::field(front, &key).filter(|day| vivarium_core::is_iso_date(day))
            })
            .collect();
        let bodies = sources
            .iter()
            .map(|source| Some(split(source.as_deref()?).body.to_owned()))
            .collect();
        let publishes = nodes.iter().any(|node| kit.is_publishable(&node.level.id));
        let unit = nodes
            .iter()
            .map(|node| {
                if publishes {
                    kit.is_publishable(&node.level.id)
                } else {
                    node.dir.is_none()
                }
            })
            .collect();
        let narrators = Narrators::read(directory, &nodes);
        let resume = tree::last_changed(work, &nodes, kit).map(|(at, _)| at);
        let together = !kit::installments(kit, work);
        let explained = if together {
            explained(directory, &nodes)
        } else {
            Vec::new()
        };
        Self {
            together,
            explained,
            nodes,
            bodies,
            starts,
            narrators,
            unit,
            resume,
        }
    }

    /// Whether `node` sits anywhere inside `ancestor`.
    pub(super) fn inside(&self, node: usize, ancestor: usize) -> bool {
        let mut at = self.nodes[node].parent;
        while let Some(parent) = at {
            if parent == ancestor {
                return true;
            }
            at = self.nodes[parent].parent;
        }
        false
    }

    /// The branches of the station type, in reading order.
    pub(super) fn stations(&self, config: &OutlineConfig) -> Vec<usize> {
        (0..self.nodes.len())
            .filter(|&at| self.nodes[at].level.id == config.stations)
            .collect()
    }

    /// What a station holds of one kind, in reading order.
    pub(super) fn within(&self, station: usize, keep: impl Fn(usize) -> bool) -> Vec<usize> {
        (station + 1..self.nodes.len())
            .take_while(|&at| self.inside(at, station))
            .filter(|&at| keep(at))
            .collect()
    }

    /// The station that holds a branch, or the branch itself when it is one.
    pub(super) fn station_of(&self, node: usize, stations: &[usize]) -> Option<usize> {
        stations
            .iter()
            .position(|&station| station == node || self.inside(node, station))
    }

    /// Where a unit stands: published, written or still to write.
    pub(super) fn state(&self, unit: usize) -> OutlineState {
        let node = &self.nodes[unit];
        if node.firm {
            return OutlineState::Published;
        }
        let words = self.bodies[unit].as_deref().map_or(0, word_count);
        if words > 0
            || matches!(
                node.saved_status,
                Some(Status::Approved | Status::Scheduled)
            )
        {
            OutlineState::Draft
        } else {
            OutlineState::ToWrite
        }
    }

    /// Where a station stands: published when all its units are, under way when any is published or written.
    pub(super) fn station_state(&self, units: &[usize]) -> OutlineState {
        let states: Vec<OutlineState> = units.iter().map(|&unit| self.state(unit)).collect();
        if !states.is_empty() && states.iter().all(|state| *state == OutlineState::Published) {
            OutlineState::Published
        } else if states.iter().any(|state| *state != OutlineState::ToWrite) {
            OutlineState::Draft
        } else {
            OutlineState::ToWrite
        }
    }

    /// The root that tells a branch: its own, or the one of what holds it.
    pub(super) fn narrator(&self, node: usize) -> Option<&str> {
        self.narrators.of(node).map(|(root, _)| root)
    }
}

/// How the outline names a unit in short: «7 (I)» inside a numbered group, its label otherwise.
pub(super) fn code(tree: &Tree, unit: usize, group: Option<usize>) -> String {
    let node = &tree.nodes[unit];
    match (
        group.and_then(|group| tree.nodes[group].number_text()),
        node.number,
    ) {
        (Some(group), Some(number)) => {
            let own = node.level.number_text(number);
            let own = if own.starts_with('(') {
                own
            } else {
                format!("({own})")
            };
            format!("{group} {own}")
        }
        _ => node.label.clone(),
    }
}

/// The heading of a station over its strip: «Episodio 4 · La carta perdida», or its label.
pub(crate) fn heading(node: &Node) -> String {
    match (node.number, node.title.as_deref()) {
        (Some(number), Some(title)) => format!("{} · {title}", node.level.label_for(number)),
        (Some(number), None) => node.level.label_for(number),
        _ => node.label.clone(),
    }
}

/// What each root's «who knows» says the reader learns, and at which branch.
fn explained(directory: &Directory, nodes: &[Node]) -> Vec<(String, usize)> {
    let moves = tree::Locations::read(directory).noted("outline", "moves-unread");
    let moves = moves.unwrap_or_default();
    roots::root_sources(directory)
        .iter()
        .flat_map(|root| {
            let moves = &moves;
            vivarium_core::read_properties(split(&root.source).front)
                .into_iter()
                .filter(|property| property.holds == Holds::WhoKnows)
                .flat_map(|property| property.values)
                .filter_map(|value| {
                    let since = value
                        .since
                        .filter(|_| value.who.as_deref() == Some("reader"))?;
                    let branch = roots::linked_now(moves, &root.id, &since)?;
                    let at = nodes.iter().position(|node| node.id == branch)?;
                    Some((root.id.clone(), at))
                })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::explained;
    use crate::base::test_folder::TestFolder;
    use crate::kit;
    use crate::store::Directory;
    use crate::tree;

    /// The secret was written when the part was in the first folder, and the part is in the second now.
    #[test]
    fn a_reader_who_learnt_it_in_a_part_that_moved_learnt_it_where_the_part_is()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = TestFolder::new("explained-moved")?;
        let part = "---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\n---\n\nUno.\n";
        let secret = "---\ntype: Secret\ntitle: Las cartas\nx-vivarium-properties:\n  - name: Quién lo sabe\n    holds: who-knows\n    values:\n      - { who: reader, value: knows, since: ../../branches/antes.md }\n---\n";
        for (path, text) in [
            ("branches/ahora.md", part),
            ("roots/secrets/cartas.md", secret),
            (
                ".vivarium/branch-locations.json",
                r#"{"branches/antes.md":"branches/ahora.md"}"#,
            ),
        ] {
            let at = root.join(path);
            fs::create_dir_all(at.parent().ok_or("no folder")?)?;
            fs::write(at, text)?;
        }
        let directory = Directory::open(&root)?;
        let nodes = tree::scan_open(&directory, &kit::default_kit()?.kit);

        let found = explained(&directory, &nodes);

        assert_eq!(found, [("roots/secrets/cartas.md".to_owned(), 0)]);
        Ok(())
    }
}
