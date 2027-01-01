//! Looking at a change to the tree: that what it names is there and it would change
//! something. Nothing is written.

use vivarium_core::is_iso_date;

use crate::kit::payload::Gender;
use crate::team::proposals::changes::look::{Looked, Looker, Refusal, refusal};
use crate::team::proposals::changes::{ChangeBlock, PartEdit};
use crate::tree::payload::BranchMove;
use crate::tree::{self, types};
use crate::writing::point_of_view::Narrators;

fn refused(why: impl Into<String>) -> Refusal {
    refusal(ChangeBlock::Refused, why)
}

fn already() -> Refusal {
    refusal(ChangeBlock::AlreadySo, "it already is that way")
}

/// The name a branch would be given, by the tree's own rule, so that no card asks for one it refuses.
pub(super) fn named(name: Option<&str>) -> Result<String, Refusal> {
    let name = tree::branch_name(name).map_err(|error| refused(error.to_string()))?;
    Ok(name.unwrap_or_default())
}

fn day_of(day: Option<&str>) -> Result<(), Refusal> {
    match day {
        Some(day) if !is_iso_date(day) => Err(refused("a day is written as YYYY-MM-DD")),
        _ => Ok(()),
    }
}

impl Looker<'_> {
    /// Where the branch `id` is, saying its name under `key`.
    pub(super) fn part(&self, id: &str, key: &str, looked: &mut Looked) -> Result<usize, Refusal> {
        let at = self
            .nodes
            .iter()
            .position(|node| node.id == id)
            .ok_or_else(|| refusal(ChangeBlock::Gone, format!("there is no branch called {id}")))?;
        looked
            .names
            .insert(key.to_owned(), tree::short_label(&self.nodes, at));
        Ok(at)
    }

    /// The type `id` among the work's, saying its name and gender.
    fn level(&self, id: &str, looked: &mut Looked) -> Result<(), Refusal> {
        let found = types::list(self.work.path(), self.kit)
            .types
            .into_iter()
            .find(|one| one.info.id == id)
            .ok_or_else(|| refused(format!("the work has no type {id}")))?;
        looked.names.insert("level".to_owned(), found.info.label);
        let gender = match found.info.gender {
            Gender::Masculine => "masculine",
            Gender::Feminine => "feminine",
        };
        looked
            .names
            .insert("levelGender".to_owned(), gender.to_owned());
        Ok(())
    }

    pub(super) fn tree(&mut self, part: Option<&str>, edit: &PartEdit) -> Result<Looked, Refusal> {
        let mut looked = Looked::default();
        if let PartEdit::New {
            parent,
            level,
            name,
        } = edit
        {
            named(name.as_deref())?;
            let parent = parent
                .as_ref()
                .map(|parent| self.part(parent, "parent", &mut looked))
                .transpose()?;
            if let Some(level) = level {
                self.level(level, &mut looked)?;
            }
            self.opens(parent);
            return Ok(looked);
        }
        let at = self.part(part.unwrap_or_default(), "part", &mut looked)?;
        self.part_edit(at, edit, &mut looked)?;
        Ok(looked)
    }

    fn part_edit(
        &mut self,
        at: usize,
        edit: &PartEdit,
        looked: &mut Looked,
    ) -> Result<(), Refusal> {
        match edit {
            PartEdit::New { .. } => Ok(()),
            PartEdit::Move { to } => self.moved_part(at, to, looked),
            PartEdit::PointOfView { root } => self.told_by(at, root.as_deref(), looked),
            _ => self.header(at, edit, looked),
        }
    }

    /// A change to what the branch's header says: what it says now, and what it would.
    fn header(&self, at: usize, edit: &PartEdit, looked: &mut Looked) -> Result<(), Refusal> {
        let node = &self.nodes[at];
        let text = |said: &Option<String>| said.clone().unwrap_or_default();
        let (now, wanted) = match edit {
            PartEdit::Type { level } => {
                if let Some(level) = level {
                    self.level(level, looked)?;
                }
                (node.stored_level.clone(), text(level))
            }
            PartEdit::Planned { day } => {
                day_of(day.as_deref())?;
                (text(&node.planned), text(day))
            }
            PartEdit::Rename { name } => (text(&node.name), named(Some(name))?),
            _ => return Err(refused("that is not said in the header")),
        };
        if now == wanted {
            return Err(already());
        }
        let shown = if matches!(edit, PartEdit::Type { .. }) {
            node.level.label.clone()
        } else {
            now.clone()
        };
        looked.before = (!now.is_empty()).then_some(shown);
        looked.seen = now;
        Ok(())
    }

    fn moved_part(
        &mut self,
        at: usize,
        to: &BranchMove,
        looked: &mut Looked,
    ) -> Result<(), Refusal> {
        match to {
            BranchMove::Before { target }
            | BranchMove::After { target }
            | BranchMove::Into { target } => {
                self.part(target, "target", looked)?;
            }
            BranchMove::Up | BranchMove::Down => {}
        }
        let node = &self.nodes[at];
        let landing = tree::landing(self.work, self.kit, &node.id, to)
            .map_err(|error| refused(error.to_string()))?;
        let parent = node.parent.map(|parent| self.nodes[parent].id.as_str());
        looked.seen = format!("{}#{:?}", parent.unwrap_or_default(), node.order);
        let elsewhere = landing.filter(|(parent, _)| *parent != node.parent);
        if let Some((parent, _)) = elsewhere {
            self.leaves(at);
            self.opens(parent);
        }
        Ok(())
    }

    fn told_by(&self, at: usize, root: Option<&str>, looked: &mut Looked) -> Result<(), Refusal> {
        if let Some(root) = root {
            let name = self.name_of(root)?;
            looked.names.insert("root".to_owned(), name);
        }
        let narrators = Narrators::read(self.work, &self.nodes);
        let now = narrators.own(at).unwrap_or_default().to_owned();
        if now == root.unwrap_or_default() {
            return Err(already());
        }
        if self.keeps(std::path::Path::new(&now)) {
            return Err(refused("the author changes that one herself"));
        }
        looked.before = self.name_of(&now).ok();
        looked.seen = now;
        Ok(())
    }
}
