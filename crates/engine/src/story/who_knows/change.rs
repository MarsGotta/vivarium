//! «En este momento»: what a secret's entries become when the author says what someone knows at the
//! end of a part. Only the lines of that person change.

use vivarium_core::{Document, RootHeader, split};

use super::types::KnowsState;
use crate::base::error::EngineError;
use crate::roots;
use crate::roots::additions::href;
use crate::roots::knowers::{self, ALWAYS, KNOWN_BY, SUSPECTS};
use crate::tree::Locations;

pub(crate) struct Change<'a> {
    pub(crate) secret: &'a str,
    /// The secret's file.
    pub(crate) file: &'a str,
    pub(crate) who: &'a str,
    /// The part the view stands at the end of.
    pub(crate) moment: &'a str,
    pub(crate) state: KnowsState,
    /// The parts of the work, in order.
    pub(crate) order: &'a [String],
    /// Where the parts the secret names are now.
    pub(crate) moves: &'a Locations,
}

/// An entry of this person that is already true at the moment.
struct Held {
    row: usize,
    since: String,
    at: Option<usize>,
    suspects: bool,
}

fn unreadable() -> EngineError {
    EngineError::Invalid("the secret's header cannot take this".to_owned())
}

fn header(file: &str) -> Result<RootHeader<'_>, EngineError> {
    RootHeader::read(split(file).front).ok_or_else(unreadable)
}

fn with_front(file: &str, front: &str) -> String {
    Document::parse(file.to_owned())
        .with_front(front)
        .source()
        .to_owned()
}

impl Change<'_> {
    fn position(&self, since: &str) -> Option<Option<usize>> {
        let path = since.split('#').next().unwrap_or_default();
        if path == ALWAYS {
            return Some(None);
        }
        let id = roots::linked_now(self.moves, self.secret, path)?;
        let at = self.order.iter().position(|one| *one == id)?;
        Some(Some(at))
    }

    /// Their entries up to the moment, by the row each holds in the list.
    fn held(&self, header: &RootHeader<'_>, through: usize) -> Vec<Held> {
        let rows = header.records(KNOWN_BY, &knowers::columns());
        rows.iter()
            .enumerate()
            .filter_map(|(row, cells)| {
                let [Some(who), Some(since), certainty] = cells.as_slice() else {
                    return None;
                };
                let theirs = roots::reference_path(self.secret, who)
                    .is_some_and(|path| path == std::path::Path::new(self.who));
                let at = self.position(since)?;
                (theirs && at.is_none_or(|at| at <= through)).then(|| Held {
                    row,
                    since: (*since).to_owned(),
                    at,
                    suspects: certainty.is_some_and(|word| word.trim() == SUSPECTS),
                })
            })
            .collect()
    }

    fn without(&self, file: String, rows: &[usize]) -> Result<String, EngineError> {
        let mut file = file;
        let mut rows = rows.to_vec();
        rows.sort_unstable();
        for row in rows.into_iter().rev() {
            let front = header(&file)?
                .without_record(KNOWN_BY, row)
                .ok_or_else(unreadable)?;
            file = with_front(&file, &front);
        }
        Ok(file)
    }

    fn with(&self, file: &str, since: String, suspects: bool) -> Result<String, EngineError> {
        let found = header(file)?;
        let rows = found.records(KNOWN_BY, &knowers::columns()).len();
        let front = found
            .with_block_record(
                KNOWN_BY,
                rows,
                &knowers::columns(),
                &[
                    Some(href(self.secret, self.who)),
                    Some(since),
                    suspects.then(|| SUSPECTS.to_owned()),
                ],
            )
            .ok_or_else(unreadable)?;
        Ok(with_front(file, &front))
    }
}

/// What the person holds at the moment, split by what it says.
struct Now<'a> {
    through: usize,
    knows: Vec<&'a Held>,
    suspects: Vec<&'a Held>,
}

fn rows(entries: &[&Held]) -> Vec<usize> {
    entries.iter().map(|one| one.row).collect()
}

impl Change<'_> {
    fn unaware(&self, held: &[Held]) -> Result<Option<String>, EngineError> {
        if held.is_empty() {
            return Ok(None);
        }
        let held: Vec<&Held> = held.iter().collect();
        self.without(self.file.to_owned(), &rows(&held)).map(Some)
    }

    /// What they knew since a part they now only suspect since that part.
    fn suspecting(&self, now: &Now<'_>) -> Result<Option<String>, EngineError> {
        if now.knows.is_empty() && !now.suspects.is_empty() {
            return Ok(None);
        }
        let since = now
            .knows
            .iter()
            .min_by_key(|one| one.at)
            .map_or_else(|| href(self.secret, self.moment), |one| one.since.clone());
        let file = self.without(self.file.to_owned(), &rows(&now.knows))?;
        if now.suspects.is_empty() {
            self.with(&file, since, true).map(Some)
        } else {
            Ok(Some(file))
        }
    }

    /// A suspicion since this very part turns into knowing; an older one stays as what came first.
    fn knowing(&self, now: &Now<'_>) -> Result<Option<String>, EngineError> {
        if !now.knows.is_empty() {
            return Ok(None);
        }
        let here: Vec<&Held> = now
            .suspects
            .iter()
            .copied()
            .filter(|one| one.at == Some(now.through))
            .collect();
        let file = self.without(self.file.to_owned(), &rows(&here))?;
        self.with(&file, href(self.secret, self.moment), false)
            .map(Some)
    }
}

/// The secret's new text, or none when it says that already.
pub(crate) fn changed(change: &Change<'_>) -> Result<Option<String>, EngineError> {
    let seen = roots::seen_file(change.file);
    if *seen == *change.file {
        return changed_lines(change);
    }
    let Some(next) = changed_lines(&Change {
        file: &seen,
        ..*change
    })?
    else {
        return Ok(None);
    };
    roots::through_old(change.file, |_| Ok(next), unreadable).map(Some)
}

fn changed_lines(change: &Change<'_>) -> Result<Option<String>, EngineError> {
    let through = change
        .order
        .iter()
        .position(|one| one == change.moment)
        .ok_or_else(|| EngineError::NotFound(change.moment.to_owned()))?;
    let held = change.held(&header(change.file)?, through);
    let (suspects, knows) = held.iter().partition(|one| one.suspects);
    let now = Now {
        through,
        knows,
        suspects,
    };
    match change.state {
        KnowsState::Unaware => change.unaware(&held),
        KnowsState::Suspects => change.suspecting(&now),
        KnowsState::Knows => change.knowing(&now),
    }
}
