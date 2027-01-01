//! The outline's view of the work: the tree in reading order, section by section, and the words of the
//! outline that name a branch. Nothing is written: the links are for showing, and the outline's own
//! text stays as the author wrote it.

use vivarium_core::{outline_links, person_links};

use crate::base::error::EngineError;
use crate::documents::outline::{
    OutlinePerson, OutlineReference, OutlineRow, OutlineStructure, Part, Shape, day_of, known,
    leaf_words, section,
};
use crate::engine::Engine;
use crate::kit::payload::TypeInfo;
use crate::kit::templates::root_types_of;
use crate::roots;
use crate::store::Directory;
use crate::tree;
use crate::writing::point_of_view::{Narrators, names_of};

impl Engine {
    /// The names of the people a table cell of the outline lists, such as «Mollie y Lev»: each stands for a
    /// character of the work by its name or an alias, and is only drawn as a link, never written.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn outline_people(
        &self,
        work_id: &str,
        texts: &[String],
    ) -> Result<Vec<Vec<OutlinePerson>>, EngineError> {
        let work = self.work(work_id)?;
        let Ok(catalogue) = roots::catalogue(&work, &root_types_of(&work)) else {
            return Ok(vec![Vec::new(); texts.len()]);
        };
        let kinds: Vec<&str> = catalogue
            .types
            .iter()
            .filter(|kind| kind.relation_member)
            .map(|kind| kind.id.as_str())
            .collect();
        let people: Vec<_> = catalogue
            .roots
            .iter()
            .filter(|root| {
                !root.malformed && !root.deprecated && kinds.contains(&root.type_id.as_str())
            })
            .collect();
        let names: Vec<Vec<String>> = people
            .iter()
            .map(|root| {
                std::iter::once(root.name.clone())
                    .chain(root.aliases.clone())
                    .collect()
            })
            .collect();
        Ok(texts
            .iter()
            .map(|text| {
                person_links(text, &names)
                    .into_iter()
                    .filter_map(|link| {
                        Some(OutlinePerson {
                            start: u32::try_from(link.start).ok()?,
                            end: u32::try_from(link.end).ok()?,
                            root_id: people.get(link.person)?.id.clone(),
                        })
                    })
                    .collect()
            })
            .collect())
    }

    /// The work in reading order, section by section: each branch that holds a plan, and each other
    /// branch at the top, with the rows below it down to what is published.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn outline_structure(&self, work_id: &str) -> Result<OutlineStructure, EngineError> {
        let path = self.work(work_id)?;
        let work = self.opened_work(&path)?;
        let (nodes, kit) = (work.nodes(), work.kit());
        let told = Narrators::opened(&work);
        let names = names_of(&path, (0..nodes.len()).map(|at| told.own(at)));
        let resume = tree::last_changed(&path, nodes, kit).map(|(at, _)| at);
        let shape = Shape::of(nodes, kit);
        let words = leaf_words(&work);
        let row = |index: usize, depth: u32| {
            let node = &nodes[index];
            OutlineRow {
                id: node.id.clone(),
                depth,
                label: node.label.clone(),
                number_text: node.number_text(),
                title: node.title.clone(),
                level: TypeInfo::from(&node.level),
                typed: node.typed,
                status: node.shown,
                day: day_of(node, kit),
                point_of_view: names.get(index).cloned().flatten(),
                words: shape.sum(index, &words),
                container: node.dir.is_some(),
                resume: resume == Some(index),
            }
        };
        let mut sections = Vec::new();
        for part in shape.sections(nodes) {
            let indices = match &part {
                Part::Branch(at) => shape.rows_of(*at),
                Part::Loose(leaves) => leaves.iter().map(|&index| (index, 0)).collect(),
            };
            let published = shape.published(&indices, nodes);
            let rows = indices
                .iter()
                .map(|&(index, depth)| row(index, depth))
                .collect();
            sections.push(section(&work, &part, rows, published));
        }
        Ok(OutlineStructure { sections })
    }

    /// The words of each text that name a branch of the work: «capítulo 12», «7 (II)», a title between quotes.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn outline_references(
        &self,
        work_id: &str,
        texts: &[String],
    ) -> Result<Vec<Vec<OutlineReference>>, EngineError> {
        let work = self.work(work_id)?;
        let directory = Directory::open(&work)?;
        let nodes = tree::scan_open(&directory, &self.work_kit(&work));
        let known = known(&nodes);
        Ok(texts
            .iter()
            .map(|text| {
                outline_links(text, &known)
                    .into_iter()
                    .filter_map(|link| {
                        Some(OutlineReference {
                            start: u32::try_from(link.start).ok()?,
                            end: u32::try_from(link.end).ok()?,
                            branch_id: nodes.get(link.target)?.id.clone(),
                        })
                    })
                    .collect()
            })
            .collect())
    }
}
