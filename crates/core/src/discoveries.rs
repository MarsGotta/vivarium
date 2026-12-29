//! «Descubrimientos» (P22): when each person finds each thing out, worked out from what the roots
//! say of who knows them, the order of the branches and where the text names them. No AI, nothing
//! kept: the engine places what the files say in positions and this arranges it.

mod edit;
#[cfg(test)]
mod tests;

pub use edit::{
    Stage, add_pending, believes, forget, happened, move_to, place, remove_pending, stage, stands,
};

/// The word of the file for who reads, who is no root.
pub const READER: &str = "reader";

/// How much someone finds out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Know {
    Suspects,
    Knows,
}

impl Know {
    /// The word of the file.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Know::Suspects => "suspects",
            Know::Knows => "knows",
        }
    }

    /// What a word of the file says; none for `not-yet` and for what is not known.
    #[must_use]
    pub fn read(word: &str) -> Option<Know> {
        match word.trim() {
            "knows" => Some(Know::Knows),
            "suspects" => Some(Know::Suspects),
            _ => None,
        }
    }
}

/// Where the `since` of a value stands in the telling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinceAt {
    /// Since before the work.
    Always,
    /// The position of a part.
    At(usize),
    /// A part that is not there any more.
    Gone,
}

/// What is to come for someone, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ahead {
    pub know: Know,
    /// The position of the part; none while it is not decided.
    pub at: Option<usize>,
    /// How the part she deleted was called.
    pub was: Option<String>,
}

/// One value of «Quién lo sabe», placed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    pub who: String,
    /// None for `not-yet`.
    pub know: Option<Know>,
    pub since: SinceAt,
    pub planned: Option<Ahead>,
    pub believes: Option<String>,
}

/// A root with who knows it, and the parts whose text names it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Secret {
    pub claims: Vec<Claim>,
    /// Positions, in order.
    pub named: Vec<usize>,
}

/// Where the telling stands.
#[derive(Debug, Clone, Copy)]
pub struct Telling<'a> {
    /// Whether each part is published or approved.
    pub published: &'a [bool],
    /// The first level of the work each part sits in.
    pub group: &'a [usize],
    /// The part being written, when there is one.
    pub here: Option<usize>,
    /// Whether the work speaks only of who reads, where naming before explaining is looked at.
    pub reader_only: bool,
}

/// Where a moment goes in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Due {
    Past,
    Now,
    Coming,
    Undecided,
}

/// Someone who finds something out, or starts to suspect it, in a part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub secret: usize,
    /// Several when the same happens to them in the same part.
    pub who: Vec<String>,
    pub know: Know,
    pub at: Option<usize>,
    /// Whether it is still to come, and so can be moved.
    pub pending: bool,
    pub when: Due,
    /// The part it was in, when she deleted it.
    pub was: Option<String>,
}

/// Something that does not add up («Para mirar»).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Look {
    /// Someone knows before suspecting.
    KnowsFirst {
        secret: usize,
        who: String,
        knows: usize,
        suspects: usize,
    },
    /// Named in the text before who reads is told.
    NamedFirst {
        secret: usize,
        named: usize,
        explained: usize,
    },
    /// A published or approved part with something planned and no sentence.
    Published {
        secret: usize,
        who: String,
        know: Know,
        at: usize,
    },
}

/// What a work's roots come to.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Discovered {
    pub moments: Vec<Finding>,
    pub looks: Vec<Look>,
    /// For each root, the last part that names it, when a whole first level has gone by since.
    pub unnamed: Vec<Option<usize>>,
}

impl Secret {
    fn knows_now(&self, who: &str) -> bool {
        self.claims.iter().any(|claim| {
            claim.who == who && claim.know == Some(Know::Knows) && claim.since != SinceAt::Gone
        })
    }

    /// What is still to come from one value.
    fn pending(&self, claim: &Claim) -> Option<Ahead> {
        if let Some(planned) = &claim.planned {
            return Some(planned.clone());
        }
        let undecided = |know| Ahead {
            know,
            at: None,
            was: None,
        };
        match (claim.know, claim.since) {
            (Some(know), SinceAt::Gone) => Some(undecided(know)),
            (None, _) if !self.knows_now(&claim.who) => Some(undecided(Know::Knows)),
            _ => None,
        }
    }

    /// Where someone comes to `know`, written or planned.
    fn reaches(&self, who: &str, know: Know) -> Option<usize> {
        let written = |claim: &Claim| match claim.since {
            SinceAt::At(at) if claim.know == Some(know) => Some(at),
            _ => None,
        };
        let planned = |claim: &Claim| {
            claim
                .planned
                .as_ref()
                .filter(|ahead| ahead.know == know)
                .and_then(|ahead| ahead.at)
        };
        self.claims
            .iter()
            .filter(|claim| claim.who == who)
            .filter_map(|claim| written(claim).or_else(|| planned(claim)))
            .min()
    }

    fn people(&self) -> Vec<&str> {
        let mut found: Vec<&str> = Vec::new();
        for claim in &self.claims {
            if !found.contains(&claim.who.as_str()) {
                found.push(&claim.who);
            }
        }
        found
    }

    /// Whether something is still to come.
    #[must_use]
    pub fn open(&self) -> bool {
        self.claims
            .iter()
            .any(|claim| self.pending(claim).is_some())
    }
}

impl Telling<'_> {
    fn when(&self, at: usize) -> Due {
        match self.here {
            Some(here) if at == here => Due::Now,
            Some(here) if at < here => Due::Past,
            _ => Due::Coming,
        }
    }

    fn published(&self, at: usize) -> bool {
        self.published.get(at).copied().unwrap_or(false)
    }

    /// Whether a whole first level lies between `last` and where the author writes.
    fn gone_by(&self, last: usize) -> bool {
        let Some(here) = self.here else {
            return false;
        };
        let Some(here_group) = self.group.get(here) else {
            return false;
        };
        (last + 1..here).any(|at| {
            let group = self.group[at];
            group != self.group[last] && group != *here_group
        })
    }

    fn written(&self, secret: usize, claim: &Claim, found: &mut Vec<Finding>) {
        let (Some(know), SinceAt::At(at)) = (claim.know, claim.since) else {
            return;
        };
        let same = |one: &&mut Finding| {
            !one.pending && one.secret == secret && one.at == Some(at) && one.know == know
        };
        match found.iter_mut().find(same) {
            Some(one) => one.who.push(claim.who.clone()),
            None => found.push(Finding {
                secret,
                who: vec![claim.who.clone()],
                know,
                at: Some(at),
                pending: false,
                when: self.when(at),
                was: None,
            }),
        }
    }

    fn coming(&self, secret: usize, who: &str, ahead: Ahead, told: &mut Discovered) {
        let Ahead { know, at, was } = ahead;
        if let Some(at) = at.filter(|at| self.published(*at)) {
            let who = who.to_owned();
            told.looks.push(Look::Published {
                secret,
                who,
                know,
                at,
            });
            return;
        }
        told.moments.push(Finding {
            secret,
            who: vec![who.to_owned()],
            know,
            at,
            pending: true,
            // Planned before where she writes and not written yet is still to come.
            when: at.map_or(Due::Undecided, |at| match self.when(at) {
                Due::Past => Due::Coming,
                due => due,
            }),
            was,
        });
    }

    fn knows_first(&self, at: usize, secret: &Secret, looks: &mut Vec<Look>) {
        for who in secret.people() {
            let knows = secret.reaches(who, Know::Knows);
            let suspects = secret.reaches(who, Know::Suspects);
            if let (Some(knows), Some(suspects)) = (knows, suspects)
                && knows < suspects
            {
                let who = who.to_owned();
                looks.push(Look::KnowsFirst {
                    secret: at,
                    who,
                    knows,
                    suspects,
                });
            }
        }
    }

    fn named_first(&self, at: usize, secret: &Secret, looks: &mut Vec<Look>) {
        if !self.reader_only {
            return;
        }
        let explained = secret.reaches(READER, Know::Knows);
        let named = secret.named.first().copied();
        if let (Some(named), Some(explained)) = (named, explained)
            && named < explained
        {
            looks.push(Look::NamedFirst {
                secret: at,
                named,
                explained,
            });
        }
    }

    fn secret(&self, at: usize, secret: &Secret, told: &mut Discovered) {
        for claim in &secret.claims {
            self.written(at, claim, &mut told.moments);
            if let Some(ahead) = secret.pending(claim) {
                self.coming(at, &claim.who, ahead, told);
            }
        }
        self.knows_first(at, secret, &mut told.looks);
        self.named_first(at, secret, &mut told.looks);
        let last = secret.named.last().copied();
        told.unnamed
            .push(last.filter(|last| secret.open() && self.gone_by(*last)));
    }

    /// The moments of the roots in reading order, what does not add up and what is not named.
    #[must_use]
    pub fn read(&self, secrets: &[Secret]) -> Discovered {
        let mut told = Discovered::default();
        for (at, secret) in secrets.iter().enumerate() {
            self.secret(at, secret, &mut told);
        }
        told.moments
            .sort_by_key(|one| (one.when, one.at.unwrap_or(usize::MAX)));
        told
    }
}
