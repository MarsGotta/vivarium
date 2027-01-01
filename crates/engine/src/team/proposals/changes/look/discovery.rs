//! Looking at a change to who finds out what: the one its views make, tried on the root without
//! writing it.

use std::collections::BTreeMap;
use std::path::Path;

use vivarium_core::{Data, Holds, properties_of, read_front, split};

use crate::roots::{self, property_views as views};
use crate::story::discoveries::DiscoveryChange;
use crate::story::discoveries::telling::tried;
use crate::team::proposals::changes::ChangeBlock;
use crate::team::proposals::changes::look::property::said_in;
use crate::team::proposals::changes::look::{Looked, Looker, Refusal, refusal, title};

/// Who finds out, and the part it happens in, when the change says one.
fn told(change: &DiscoveryChange) -> (&str, Option<&str>) {
    match change {
        DiscoveryChange::Place { who, part, .. } => (who, part.as_deref()),
        DiscoveryChange::Stand { who, part, .. } | DiscoveryChange::Reached { who, part, .. } => {
            (who, Some(part))
        }
        DiscoveryChange::Stage { who, .. }
        | DiscoveryChange::Remove { who }
        | DiscoveryChange::Believes { who, .. }
        | DiscoveryChange::Add { who, .. } => (who, None),
    }
}

/// Whether what the root at `root` writes as `written` is `who`: whoever reads, or a root by its id.
fn means(root: &str, written: &str, who: &str) -> bool {
    written == who
        || roots::reference_path(root, written).is_some_and(|path| path == Path::new(who))
}

/// What the root says now of `who`, but for who they are: a change about them may write over it.
fn what_is_said_of(front: &str, root: &str, who: &str) -> Vec<String> {
    let properties = read_front(front).map_or_else(Vec::new, |data: Data| properties_of(&data));
    let values = properties
        .iter()
        .filter(|one| one.holds == Holds::WhoKnows)
        .flat_map(|one| views::property(one).values);
    let theirs = values.filter(|value| {
        let written = value.who.as_deref();
        written.is_some_and(|written| means(root, written, who))
    });
    theirs
        .flat_map(|mut value| {
            value.who = None;
            said_in(&value)
        })
        .collect()
}

/// What the root says now about who knows.
fn known(front: &str) -> String {
    let properties = read_front(front).map_or_else(Vec::new, |data: Data| properties_of(&data));
    let knowing: Vec<_> = properties
        .iter()
        .filter(|one| one.holds == Holds::WhoKnows)
        .map(views::property)
        .collect();
    serde_json::to_string(&knowing).unwrap_or_default()
}

/// The property the change would make, when the root keeps nobody yet and the change names it.
fn made(front: &str, change: &DiscoveryChange) -> Option<String> {
    let (DiscoveryChange::Add { property, .. } | DiscoveryChange::Reached { property, .. }) =
        change
    else {
        return None;
    };
    (known(front) == "[]" && !property.is_empty()).then(|| property.clone())
}

impl Looker<'_> {
    pub(super) fn discovery(
        &mut self,
        root: &str,
        change: &DiscoveryChange,
    ) -> Result<Looked, Refusal> {
        let source = self.root(root)?;
        let turned = roots::turned(&source);
        let mut looked = Looked::default();
        looked.names.insert("root".to_owned(), title(&source, root));
        self.discovered(change, &mut looked.names)?;
        if let Some(property) = made(split(&turned).front, change) {
            looked.names.insert("property".to_owned(), property);
        }
        let next = tried(self.work, self.kit, (root, &turned), change)
            .map_err(|error| refusal(ChangeBlock::Refused, error.to_string()))?;
        if next == *turned {
            return Err(refusal(
                ChangeBlock::AlreadySo,
                "the root already says that",
            ));
        }
        let before = what_is_said_of(split(&turned).front, root, told(change).0);
        self.unspoken(root, before.iter().map(String::as_str))?;
        looked.seen = known(split(&turned).front);
        self.simulated.insert(root.to_owned(), next);
        Ok(looked)
    }

    /// Says in `names` who finds out and where.
    fn discovered(
        &self,
        change: &DiscoveryChange,
        names: &mut BTreeMap<String, String>,
    ) -> Result<(), Refusal> {
        let (who, part) = told(change);
        if who != vivarium_core::READER {
            names.insert("who".to_owned(), self.name_of(who)?);
        }
        let Some(part) = part else { return Ok(()) };
        let at = self
            .nodes
            .iter()
            .position(|node| node.id == part)
            .ok_or_else(|| {
                refusal(
                    ChangeBlock::Gone,
                    format!("there is no branch called {part}"),
                )
            })?;
        self.branch_called(at, names);
        Ok(())
    }
}
