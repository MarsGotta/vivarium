//! What a run proposes for a part's close, checked and kept as one card each.

use std::io;
use std::path::Path;

use vivarium_core::{Move, RootHeader, field, quoted_body_range, same_name, split};

use super::{Record, Target, invalid, new_close, read_plan, section_target, source};
use crate::base::error::EngineError;
use crate::base::random;
use crate::kit::FunctionsConfig;
use crate::kit::payload::RootType;
use crate::roots::{self, WHERE_WE_ARE};
use crate::store::decisions::CloseStatus;
use crate::store::{Directory, Store};
use crate::team::closing::run::{Change, DiscoveryProposal, FunctionProposal, PlanProposal};
use crate::team::payload::{CloseKind, CloseProposal};
use crate::voice;
use crate::voice::payload::VoiceChange;

/// A root the AI proposes to create.
pub(crate) struct NewRoot<'a> {
    /// Where it goes in the work.
    pub(crate) path: &'a str,
    /// Its name and the label of its type.
    pub(crate) title: &'a str,
    pub(crate) type_label: &'a str,
    /// What the card says it is, in a line.
    pub(crate) summary: &'a str,
    /// The whole file.
    pub(crate) text: &'a str,
}

/// What a proposal for a place that still tells a replaced version needs to know of it.
pub(crate) struct Place<'a> {
    /// What the author calls the place.
    pub(crate) name: &'a str,
    /// The decision's retired phrases.
    pub(crate) phrases: &'a [String],
}

impl Record {
    pub(crate) fn propose(
        &mut self,
        store: &mut Store,
        work: &Directory,
        mut change: Change,
        types: &[RootType],
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        if change.path == WHERE_WE_ARE {
            change.quote = change.quote.trim().to_owned();
            change.replacement = change.replacement.trim().to_owned();
        }
        // A retried MCP request has the same receipt and leaves one card.
        if let Some(prior) = self.proposals().unwrap_or_default().iter().find(|prior| {
            prior.target == change.path
                && prior.quote == change.quote
                && prior.replacement == change.replacement
        }) {
            return Ok(prior.id.clone());
        }
        let (proposal, target) = proposal(work, change, types)?;
        let id = proposal.id.clone();
        let data = self.initialize()?;
        data.targets.insert(id.clone(), target);
        data.proposals.push(proposal);
        self.save(store)?;
        Ok(id)
    }

    /// Takes back a proposal of the run that is going on, which saw that it was wrong. Once the run has ended
    /// they are the author's to decide.
    pub(crate) fn withdraw(&mut self, store: &mut Store, id: &str) -> Result<String, EngineError> {
        let unknown = || {
            EngineError::Invalid("there is no waiting proposal of this run with that id".to_owned())
        };
        if self.prepared() || self.data.is_none() {
            return Err(unknown());
        }
        let data = self.data_mut()?;
        let at = data
            .proposals
            .iter()
            .position(|one| one.id == id && one.status == CloseStatus::Pending)
            .ok_or_else(unknown)?;
        data.proposals.remove(at);
        data.targets.remove(id);
        self.save(store)?;
        Ok(id.to_owned())
    }

    /// Keeps a change to the plan of the part's episode, quoting an exact passage of its body, with
    /// what is still left to decide.
    pub(crate) fn propose_plan(
        &mut self,
        store: &mut Store,
        work: &Directory,
        plan: &str,
        change: PlanProposal,
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        let source = read_plan(work, plan)?;
        let (question, range) = plan_change(&source, &change)?;
        let PlanProposal {
            quote, replacement, ..
        } = change;
        if let Some(prior) = self.prior(plan, &quote, &replacement) {
            return Ok(prior);
        }
        let body = split(&source).body;
        let at = range.start - (source.len() - body.len());
        let (section, target) = section_target(body, at);
        let id = random::uuid()?;
        let data = self.initialize()?;
        data.targets.insert(id.clone(), target);
        data.proposals.push(CloseProposal {
            id: id.clone(),
            target: plan.to_owned(),
            title: None,
            root_type: None,
            section,
            quote,
            replacement,
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind: CloseKind::Plan,
            note: Some(question),
            found: None,
            by: None,
        });
        self.save(store)?;
        Ok(id)
    }

    /// Keeps a change to one place that still tells a version a decision replaced: the quote must tell
    /// a retired phrase, and the replacement must not. A root is proposed as a root; any other
    /// document of the work as an exact edit of its body, with the retired phrase as its note.
    pub(crate) fn propose_place(
        &mut self,
        store: &mut Store,
        work: &Directory,
        change: Change,
        types: &[RootType],
        place: &Place<'_>,
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        let told = check_place_change(&change, place.phrases)?;
        if change.path.starts_with("roots/") {
            return self.propose(store, work, change, types);
        }
        let source = read_plan(work, &change.path)?;
        self.push_place(store, &source, change, (place.name, told))
    }

    /// Keeps a change to the body of a place that is not a root, quoting it exactly once.
    fn push_place(
        &mut self,
        store: &mut Store,
        source: &str,
        change: Change,
        (name, told): (&str, String),
    ) -> Result<String, EngineError> {
        let invalid_quote = || {
            EngineError::Invalid(
                "the quote is not in the body of that place exactly once".to_owned(),
            )
        };
        let range = quoted_body_range(source, &change.quote, false).ok_or_else(invalid_quote)?;
        if change.quote == change.replacement || change.replacement.trim().is_empty() {
            return Err(invalid());
        }
        if let Some(prior) = self.prior(&change.path, &change.quote, &change.replacement) {
            return Ok(prior);
        }
        let body = split(source).body;
        let at = range.start - (source.len() - body.len());
        let (section, target) = section_target(body, at);
        let id = random::uuid()?;
        let data = self.initialize()?;
        data.targets.insert(id.clone(), target);
        data.proposals.push(CloseProposal {
            id: id.clone(),
            target: change.path,
            title: Some(name.to_owned()),
            root_type: None,
            section,
            quote: change.quote,
            replacement: change.replacement,
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind: CloseKind::Plan,
            note: Some(told),
            found: None,
            by: None,
        });
        self.save(store)?;
        Ok(id)
    }

    /// Keeps a root the work does not have yet, with its whole text, for the author to accept. Accepting
    /// creates the file; it never replaces one.
    pub(crate) fn propose_new_root(
        &mut self,
        store: &mut Store,
        work: &Directory,
        new: NewRoot<'_>,
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        if work.read(Path::new(new.path)).is_ok() {
            return Err(EngineError::Invalid("that root already exists".to_owned()));
        }
        if let Some(prior) = self.prior(new.path, "", new.text) {
            return Ok(prior);
        }
        let id = random::uuid()?;
        let data = self.initialize()?;
        data.targets.insert(id.clone(), Target::NewRoot);
        data.proposals.push(CloseProposal {
            id: id.clone(),
            target: new.path.to_owned(),
            title: Some(new.title.to_owned()),
            root_type: Some(new.type_label.to_owned()),
            section: None,
            quote: String::new(),
            replacement: new.text.to_owned(),
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind: CloseKind::Root,
            note: Some(new.summary.to_owned()),
            found: None,
            by: None,
        });
        self.save(store)?;
        Ok(id)
    }

    /// Starts a new round of proposals when every earlier one was decided, so that a decision can
    /// look for what still tells its old version once more. Returns whether a round can run.
    pub(crate) fn begin_round(&mut self, store: &mut Store) -> Result<bool, EngineError> {
        let pending = self
            .proposals()
            .unwrap_or_default()
            .iter()
            .any(|item| item.status == CloseStatus::Pending);
        if pending {
            return Ok(false);
        }
        self.data = Some(new_close()?);
        self.save(store)?;
        Ok(true)
    }

    /// Keeps one dated entry for the practice log of the author space, to be added when the author
    /// accepts it. `log` is the log's path in the space and `title` its heading when it is new.
    pub(crate) fn propose_practice(
        &mut self,
        store: &mut Store,
        log: &str,
        title: &str,
        entry: &str,
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        let entry = entry.trim();
        if entry.is_empty() || entry.chars().count() > 1_200 {
            return Err(EngineError::Invalid(
                "a practice entry is a short note of what the part showed".to_owned(),
            ));
        }
        if let Some(prior) = self.prior(log, "", entry) {
            return Ok(prior);
        }
        let id = random::uuid()?;
        self.initialize()?.proposals.push(CloseProposal {
            id: id.clone(),
            target: log.to_owned(),
            title: None,
            root_type: None,
            section: Some(title.to_owned()),
            quote: String::new(),
            replacement: entry.to_owned(),
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind: CloseKind::Practice,
            note: None,
            found: None,
            by: None,
        });
        self.save(store)?;
        Ok(id)
    }

    /// Keeps what one character moves in the part that is closing, to be written in the part's own
    /// front matter when the author accepts it. The character and the arc are resolved against the
    /// work's roots, and a proposal for a part the author is not closing is refused.
    pub(crate) fn propose_function(
        &mut self,
        store: &mut Store,
        work: &Directory,
        config: &FunctionsConfig,
        change: FunctionProposal,
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        let entry = function_entry(work, config, &change)?;
        let branch = self.branch.clone();
        let line = entry.line();
        if let Some(prior) = self.prior(&branch, "", &line) {
            return Ok(prior);
        }
        let id = random::uuid()?;
        self.initialize()?.proposals.push(CloseProposal {
            id: id.clone(),
            target: branch,
            title: Some(entry.who.clone()),
            root_type: None,
            section: entry.arc.clone(),
            quote: String::new(),
            replacement: line,
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind: CloseKind::Function,
            note: None,
            found: None,
            by: None,
        });
        self.save(store)?;
        Ok(id)
    }

    /// Keeps who finds something out in the part, for the author to decide.
    pub(crate) fn propose_discovery(
        &mut self,
        store: &mut Store,
        work: &Directory,
        kit: &vivarium_core::Kit,
        change: &DiscoveryProposal,
    ) -> Result<String, EngineError> {
        let branch = self.branch.clone();
        self.discovered(store, work, (&branch, kit), change)
    }

    /// Keeps a voice change the assistant proposes, quoting a passage of the branch's body.
    pub(crate) fn propose_voice(
        &mut self,
        store: &mut Store,
        work: &Directory,
        branch: &str,
        text: &str,
        quote: &str,
        mut change: VoiceChange,
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        let text = one_line(text);
        change.how = change.how.as_deref().map(one_line);
        let source = String::from_utf8(work.read(Path::new(branch))?).map_err(io::Error::other)?;
        if text.is_empty() || !shown_by_the_part(split(&source).body, quote, &change) {
            return Err(EngineError::Invalid(format!(
                "a voice proposal needs a text and exact quotes of the part, at most {MORE_PASSAGES} of them in `also`"
            )));
        }
        let target = voice::target(change.toward, &change.kind)
            .to_string_lossy()
            .into_owned();
        if let Some(prior) = self.prior(&target, quote, &text) {
            return Ok(prior);
        }
        let proposal = voice_proposal(random::uuid()?, target, quote, text, change);
        let id = proposal.id.clone();
        self.initialize()?.proposals.push(proposal);
        self.save(store)?;
        Ok(id)
    }
}

/// The open question of a plan proposal, and where its quote is in the plan: or why it cannot stand.
fn plan_change(
    source: &str,
    change: &PlanProposal,
) -> Result<(String, std::ops::Range<usize>), EngineError> {
    let question = change
        .question
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let range = quoted_body_range(source, &change.quote, false).ok_or_else(invalid)?;
    if question.is_empty()
        || change.quote == change.replacement
        || change.replacement.trim().is_empty()
    {
        return Err(invalid());
    }
    Ok((question, range))
}

fn voice_proposal(
    id: String,
    target: String,
    quote: &str,
    replacement: String,
    change: VoiceChange,
) -> CloseProposal {
    CloseProposal {
        id,
        target,
        title: None,
        root_type: None,
        section: None,
        quote: quote.to_owned(),
        replacement,
        edited: None,
        status: CloseStatus::Pending,
        voice: Some(change),
        kind: CloseKind::Root,
        note: None,
        found: None,
        by: None,
    }
}

/// How many passages may explain a voice proposal, besides its quote.
pub(super) const MORE_PASSAGES: usize = 5;

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether every passage a voice proposal shows as the author's is in the part word for word.
pub(super) fn shown_by_the_part(body: &str, quote: &str, change: &VoiceChange) -> bool {
    quotes_exactly(body, quote, change.cut.as_deref())
        && change.also.len() <= MORE_PASSAGES
        && change
            .also
            .iter()
            .all(|more| quotes_exactly(body, &more.quote, more.cut.as_deref()))
}

/// Whether the quote is in the body exactly, and the part to cut, when there is one, is in the quote.
fn quotes_exactly(body: &str, quote: &str, cut: Option<&str>) -> bool {
    !quote.trim().is_empty()
        && body.contains(quote)
        && cut.is_none_or(|cut| !cut.is_empty() && quote.contains(cut))
}

pub(super) fn proposal(
    work: &Directory,
    change: Change,
    types: &[RootType],
) -> Result<(CloseProposal, Target), EngineError> {
    let source = source(work, &change.path, false).map_err(|_| unchangeable(&change.path))?;
    let text = source.as_deref().unwrap_or_default();
    let parts = split(text);
    let is_root = change.path != WHERE_WE_ARE;
    let Change {
        quote,
        replacement,
        note,
        ..
    } = change;
    let range = quoted_body_range(text, &quote, !is_root).ok_or_else(not_quoted)?;
    if quote == replacement || replacement.trim().is_empty() {
        return Err(invalid());
    }
    let at = range.start - (text.len() - parts.body.len());
    let title = is_root.then(|| field(parts.front, "title").unwrap_or_else(|| change.path.clone()));
    let root_type = field(parts.front, "type")
        .and_then(|name| types.iter().find(|kind| kind.id == name))
        .map(|kind| kind.label.clone());
    let (section, target) = match (is_root, source.is_some()) {
        (true, _) => section_target(parts.body, at),
        (false, true) => (None, Target::State),
        (false, false) => (None, Target::Missing),
    };
    Ok((
        CloseProposal {
            id: random::uuid()?,
            target: change.path,
            title,
            root_type,
            section,
            quote,
            replacement,
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind: CloseKind::Root,
            note,
            found: None,
            by: None,
        },
        target,
    ))
}

/// The move a proposal names, with the character and the arc written as the work's roots call them.
fn function_entry(
    work: &Directory,
    config: &FunctionsConfig,
    change: &FunctionProposal,
) -> Result<Move, EngineError> {
    let moves = change
        .moves
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let (who, arc) = named_roots(work, config, change);
    let (Some(who), true) = (who, change.arc.is_none() || arc.is_some()) else {
        return Err(EngineError::Invalid(
            "a function names a character and an arc that are roots of the work (see list_roots) and says what it moves"
                .to_owned(),
        ));
    };
    let entry = Move {
        who,
        arc,
        text: moves,
    };
    Move::parse(&entry.line())
        .filter(|parsed| *parsed == entry)
        .ok_or_else(|| {
            EngineError::Invalid("what a character moves is one sentence of text".to_owned())
        })
}

/// The names of the character and of the arc a proposal asks for, when the work has roots that answer
/// to them by name, alias or root id.
fn named_roots(
    work: &Directory,
    config: &FunctionsConfig,
    change: &FunctionProposal,
) -> (Option<String>, Option<String>) {
    let (mut who, mut arc) = (None, None);
    for source in roots::root_sources(work) {
        let Some(header) = RootHeader::read(split(source.seen()).front) else {
            continue;
        };
        let root = source.summary(&header);
        if root.deprecated || root.malformed {
            continue;
        }
        let answers = |asked: &str| {
            root.id == asked
                || std::iter::once(&root.name)
                    .chain(&root.aliases)
                    .any(|name| same_name(name, asked))
        };
        if config.character_types.contains(&root.type_id) && answers(&change.character) {
            who = who.or(Some(root.name.clone()));
        } else if root.type_id == config.arc_type && change.arc.as_deref().is_some_and(answers) {
            arc = arc.or(Some(root.name.clone()));
        }
    }
    (who, arc)
}

/// What `propose_change` can change.
const CHANGEABLE: &str = "propose_change changes the body of a root that exists, or where-we-are.md: it makes no new root and changes no property";

fn unchangeable(path: &str) -> EngineError {
    EngineError::Invalid(format!("{path} cannot be changed: {CHANGEABLE}"))
}

fn not_quoted() -> EngineError {
    EngineError::Invalid(format!(
        "the quote must be in the body exactly once (all of it, for where-we-are.md): {CHANGEABLE}"
    ))
}

/// The retired phrase a change to a place tells away: its quote must tell one, and its replacement none.
fn check_place_change(change: &Change, phrases: &[String]) -> Result<String, EngineError> {
    let Some(told) = vivarium_core::find_retired(&change.quote, phrases)
        .into_iter()
        .next()
    else {
        return Err(EngineError::Invalid(
            "the quote does not tell any retired phrase of the decision".to_owned(),
        ));
    };
    if !vivarium_core::find_retired(&change.replacement, phrases).is_empty() {
        return Err(EngineError::Invalid(
            "the replacement still tells a retired phrase of the decision".to_owned(),
        ));
    }
    Ok(told.phrase)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::payload::VoiceChange;
    use crate::voice::payload::VoiceQuote;
    use crate::voice::payload::VoiceToward;

    #[test]
    fn every_passage_shown_as_the_authors_is_in_the_part_word_for_word() {
        let body = "Nora amarró la barca despacio, por no volver aún a casa. No dijo nada.\n";
        let with = |also: &[(&str, Option<&str>)]| VoiceChange {
            toward: VoiceToward::Current,
            kind: "narrative".to_owned(),
            kind_name: String::new(),
            cut: None,
            work: "Tidewater".to_owned(),
            place: String::new(),
            how: None,
            replaces: None,
            also: also
                .iter()
                .map(|(quote, cut)| VoiceQuote {
                    quote: (*quote).to_owned(),
                    cut: cut.map(str::to_owned),
                })
                .collect(),
            agent: None,
        };
        let quote = "No dijo nada.";
        let real = (
            "despacio, por no volver aún a casa",
            Some(", por no volver aún a casa"),
        );
        assert!(shown_by_the_part(body, quote, &with(&[real])));
        for invented in [
            ("Nora lloró.", None),
            ("No dijo nada.", Some("lloró")),
            ("  ", None),
        ] {
            assert!(!shown_by_the_part(body, quote, &with(&[real, invented])));
        }
        assert!(!shown_by_the_part(
            body,
            quote,
            &with(&[real; MORE_PASSAGES + 1])
        ));
    }
}
