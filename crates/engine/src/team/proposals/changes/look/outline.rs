//! Looking at a change to the outline: what it writes over, as it is now. Nothing is written.

use std::io::ErrorKind;
use std::path::Path;

use vivarium_core::{lead_narrator, split, when_line};

use crate::documents::outline::{OutlineChange, Snapshot, SnapshotInput};
use crate::documents::views;
use crate::kit;
use crate::roots;
use crate::store::hash;
use crate::team::proposals::changes::ChangeBlock;
use crate::team::proposals::changes::look::parts::named;
use crate::team::proposals::changes::look::{Looked, Looker, Refusal, refusal};
use crate::tree;

/// The outline's file.
const OUTLINE: &str = "outline.md";

fn refused(why: impl Into<String>) -> Refusal {
    refusal(ChangeBlock::Refused, why)
}

/// The branches an outline change names.
fn named_by(change: &OutlineChange) -> Vec<&str> {
    match change {
        OutlineChange::Summary { branch, .. }
        | OutlineChange::Narrator { branch, .. }
        | OutlineChange::Move { branch, .. }
        | OutlineChange::Day { branch, .. } => vec![branch],
        OutlineChange::AddUnit { parent, before } => std::iter::once(parent)
            .chain(before)
            .map(String::as_str)
            .collect(),
        OutlineChange::Station { station, .. }
        | OutlineChange::Duplicate { station }
        | OutlineChange::Remove { station } => vec![station],
        OutlineChange::Thread { marks, .. } => {
            marks.iter().map(|mark| mark.station.as_str()).collect()
        }
        OutlineChange::AddStation | OutlineChange::Scheme { .. } => Vec::new(),
    }
}

/// What a branch's own file says that the outline's changes can write over.
struct Own {
    name: Option<String>,
    when: Option<String>,
    starts: Option<String>,
}

impl Own {
    fn day(&self) -> Option<String> {
        self.when.clone().or_else(|| self.starts.clone())
    }
}

impl Looker<'_> {
    pub(super) fn outline(&mut self, change: &OutlineChange) -> Result<Looked, Refusal> {
        let mut looked = Looked::default();
        let named = named_by(change);
        for (index, id) in named.iter().enumerate() {
            let key = if index == 0 {
                "part".to_owned()
            } else {
                format!("part{index}")
            };
            self.part(id, &key, &mut looked)?;
        }
        allowed(change)?;
        self.grouping(&mut looked);
        let outline = self.outline_text()?;
        let mut seen = vec![hash(outline.as_bytes())];
        for id in &named {
            let own = self.own(id)?;
            seen.push(format!("{:?}{:?}{:?}", own.name, own.when, own.starts));
        }
        looked.seen = hash(seen.join("\n").as_bytes());
        looked.before = self.replaced(change, &outline)?;
        self.outline_unspoken(&named, looked.before.as_deref())?;
        self.unit_added(change);
        Ok(looked)
    }

    /// A unit added to one that is a single file makes a folder of it.
    fn unit_added(&mut self, change: &OutlineChange) {
        let OutlineChange::AddUnit { parent, .. } = change else {
            return;
        };
        let parent = self.nodes.iter().position(|node| node.id == *parent);
        self.opens(parent);
    }

    fn outline_unspoken(&self, named: &[&str], before: Option<&str>) -> Result<(), Refusal> {
        let said = before.map(|before| before.split(" · "));
        let from = named.first().copied().unwrap_or(OUTLINE);
        self.unspoken(from, said.into_iter().flatten())
    }

    /// The outline as it is: one that is not there says nothing, one that cannot be read refuses.
    fn outline_text(&self) -> Result<String, Refusal> {
        let unread = || refused("the outline cannot be read");
        match self.work.read(Path::new(OUTLINE)) {
            Ok(bytes) => String::from_utf8(bytes).map_err(|_| unread()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
            Err(_) => Err(unread()),
        }
    }

    fn own(&self, id: &str) -> Result<Own, Refusal> {
        let bytes = self
            .work
            .read(Path::new(id))
            .map_err(|_| refused(format!("{id} cannot be read")))?;
        let source = String::from_utf8_lossy(&bytes);
        let parts = split(&source);
        let key = kit::scenes(self.kit).timeline.starts_key;
        let node = self.nodes.iter().find(|node| node.id == id);
        Ok(Own {
            name: node.and_then(|node| node.name.clone().or_else(|| node.title.clone())),
            when: when_line(parts.body, kit::view_words(self.kit).outline.when_word())
                .map(str::to_owned),
            starts: vivarium_core::field(parts.front, &key),
        })
    }

    /// The words the change would put others in the place of, for the card to show.
    fn replaced(&self, change: &OutlineChange, outline: &str) -> Result<Option<String>, Refusal> {
        Ok(match change {
            OutlineChange::Summary { branch, .. } => self.line_said(branch, outline, after_lead),
            OutlineChange::Narrator { branch, .. } => self.line_said(branch, outline, |_, lead| {
                lead_narrator(lead).map(str::to_owned)
            }),
            OutlineChange::Day { branch, .. } => self.own(branch)?.day(),
            OutlineChange::Station {
                station,
                name,
                summary,
                day,
            } => {
                let own = self.own(station)?;
                let asked = [name.is_some(), summary.is_some(), day.is_some()];
                let now = self.station_now(station, outline, own);
                let said: Vec<String> = now
                    .into_iter()
                    .zip(asked)
                    .filter_map(|(now, asked)| now.filter(|_| asked))
                    .collect();
                (!said.is_empty()).then(|| said.join(" · "))
            }
            _ => None,
        })
    }

    fn snapshot(&self, outline: &str) -> Option<Snapshot> {
        let path = self.work.path();
        let config = kit::outline(self.kit, kit::work_form(path).as_deref())?;
        let words = kit::view_words(self.kit);
        let catalogue = roots::catalogue(path, self.types).ok()?;
        let names = views::names_of(&catalogue);
        let input = SnapshotInput {
            work: path,
            dir: self.work,
            kit: self.kit,
            config: &config,
            words: &words,
            names: &names,
        };
        Some(Snapshot::take(&input, outline))
    }

    /// What `read` takes from the line the outline has about a branch.
    fn line_said(
        &self,
        branch: &str,
        outline: &str,
        read: impl Fn(&str, &str) -> Option<String>,
    ) -> Option<String> {
        let snap = self.snapshot(outline)?;
        let (index, lead) = snap.line(snap.at(branch)?)?;
        read(&snap.text_of(index)?, lead)
    }

    /// A group's name, what it tells and when it starts.
    fn station_now(&self, station: &str, outline: &str, own: Own) -> [Option<String>; 3] {
        let snap = self.snapshot(outline);
        let said = |find: fn(&Snapshot, usize) -> Option<usize>| {
            let snap = snap.as_ref()?;
            snap.text_of(find(snap, snap.at(station)?)?)
        };
        let day = own.day().or_else(|| said(Snapshot::when));
        [own.name, said(Snapshot::summary), day]
    }

    /// Says what the tree calls the branches that group others.
    fn grouping(&self, looked: &mut Looked) {
        let Some(grouping) = tree::grouping_type(&self.nodes) else {
            return;
        };
        let names = &mut looked.names;
        names.insert("group".to_owned(), grouping.label.clone());
        if grouping.gender == vivarium_core::Gender::Feminine {
            names.insert("groupGender".to_owned(), "feminine".to_owned());
        }
    }
}

/// The sentence of a unit's line, without the lead that names the unit.
fn after_lead(block: &str, lead: &str) -> Option<String> {
    let said = block.lines().find_map(|line| line.split_once(lead))?.1;
    let said = said.trim_start_matches(['.', ':', ' ', '*']).trim();
    (!said.is_empty()).then(|| said.to_owned())
}

/// The names a change gives to groups, which are branches.
fn groups_named(change: &OutlineChange) -> Result<(), Refusal> {
    let names: Vec<&String> = match change {
        OutlineChange::Station { name, .. } => name.iter().collect(),
        OutlineChange::Scheme { stations } => stations.iter().map(|one| &one.name).collect(),
        _ => Vec::new(),
    };
    names
        .into_iter()
        .try_for_each(|name| named(Some(name)).map(drop))
}

fn allowed(change: &OutlineChange) -> Result<(), Refusal> {
    groups_named(change)?;
    let day_of = |day: &str| {
        let written = vivarium_core::is_iso_date(day);
        written
            .then_some(())
            .ok_or_else(|| refused("a day is written as YYYY-MM-DD"))
    };
    match change {
        OutlineChange::Day { day, .. } => day_of(day),
        OutlineChange::Station { day, .. } => day
            .as_deref()
            .filter(|day| !day.is_empty())
            .map_or(Ok(()), day_of),
        OutlineChange::Remove { .. } => Err(refused(
            "only the author takes a part or a group of parts away: say in your answer which one and why",
        )),
        OutlineChange::Move { .. } => Err(refused("moving is asked with part.move")),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::{OutlineChange, allowed};

    /// No action of the assistants deletes, so the refusal names none.
    #[test]
    fn taking_a_station_away_is_refused_as_something_only_the_author_does() {
        let asked = OutlineChange::Remove {
            station: "branches/uno.md".to_owned(),
        };
        let why = allowed(&asked)
            .err()
            .map(|refusal| refusal.why)
            .unwrap_or_default();
        assert_eq!(
            why,
            "only the author takes a part or a group of parts away: say in your answer which one and why"
        );
    }
}
