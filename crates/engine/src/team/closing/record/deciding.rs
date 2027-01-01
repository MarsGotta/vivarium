//! The author's decision on a card: written, logged and told, also after it was cut off, and taken back.

use std::io;
use std::path::Path;

use vivarium_core::with_breaks_of;

use super::accepting::{accepted_write, write_decided};
use super::{Deciding, Record, invalid};
use crate::base::error::EngineError;
use crate::base::who::CommentAuthor;
use crate::roots::undo;
use crate::store::decisions::CloseStatus;
use crate::store::outcomes::Decided;
use crate::store::{self, Action, Decision, Directory, Store};
use crate::team::payload::{CloseDecision, CloseKind, CloseProposal};
use crate::voice;

impl Record {
    /// Whether `id` is an accepted proposal of the work that can open again.
    pub(crate) fn can_reopen(&self, id: &str) -> Result<(), EngineError> {
        let data = self.data.as_ref().ok_or_else(invalid)?;
        data.proposals
            .iter()
            .any(|item| {
                item.id == id && item.status == CloseStatus::Accepted && item.voice.is_none()
            })
            .then_some(())
            .ok_or_else(invalid)
    }

    /// Opens an accepted proposal again after its acceptance was taken back, under the next revision of its id.
    pub(crate) fn reopen(&mut self, store: &mut Store, id: &str) -> Result<String, EngineError> {
        let data = self.data_mut()?;
        let proposal = data
            .proposals
            .iter_mut()
            .find(|item| {
                item.id == id && item.status == CloseStatus::Accepted && item.voice.is_none()
            })
            .ok_or_else(invalid)?;
        let next = undo::next_id(id);
        proposal.id.clone_from(&next);
        proposal.status = CloseStatus::Pending;
        proposal.edited = None;
        if let Some(target) = data.targets.remove(id) {
            data.targets.insert(next.clone(), target);
        }
        self.save(store)?;
        Ok(next)
    }

    pub(crate) fn decide(
        &mut self,
        store: &mut Store,
        work: &Directory,
        branch: &str,
        id: &str,
        choice: CloseDecision,
        at: String,
    ) -> Result<(), EngineError> {
        self.recover(store, work, branch)?;
        let proposal = self.pending(id)?;
        let write = match &choice {
            CloseDecision::Accept { edited } => {
                let target = self.data.as_ref().and_then(|data| data.targets.get(id));
                Some(accepted_write(
                    (work, branch),
                    proposal,
                    target,
                    edited.as_deref(),
                    &at,
                )?)
            }
            CloseDecision::Reject { .. } => None,
        };
        let proposal = proposal.clone();
        self.data_mut()?.deciding = Some(Deciding {
            id: id.to_owned(),
            at,
            choice,
            result: write.as_ref().map(|(text, _)| store::hash(text.as_bytes())),
        });
        self.save(store)?;
        if let Some((text, base)) = write {
            write_decided(store, work, &proposal, &text, base.as_deref())?;
        }
        self.complete(store, work, branch)
    }

    /// Reconcile an interrupted decision before displaying it or attempting another one.
    pub(crate) fn recover(
        &mut self,
        store: &mut Store,
        work: &Directory,
        branch: &str,
    ) -> Result<(), EngineError> {
        let Some(deciding) = self.data.as_ref().and_then(|data| data.deciding.as_ref()) else {
            return Ok(());
        };
        let written = if let Some(result) = &deciding.result {
            let proposal = self.pending(&deciding.id)?;
            match read_decided(work, proposal) {
                Ok(bytes) => store::hash(&bytes) == *result,
                Err(error) if error.kind() == io::ErrorKind::NotFound => false,
                Err(error) => return Err(error.into()),
            }
        } else {
            true
        };
        if written {
            self.complete(store, work, branch)
        } else {
            self.data_mut()?.deciding = None;
            self.save(store)
        }
    }

    fn complete(
        &mut self,
        store: &mut Store,
        work: &Directory,
        branch: &str,
    ) -> Result<(), EngineError> {
        let data = self.data_mut()?;
        let deciding = data.deciding.take().ok_or_else(invalid)?;
        let proposal = data
            .proposals
            .iter_mut()
            .find(|item| item.id == deciding.id)
            .ok_or_else(invalid)?;
        let words = written_words(work, proposal, &deciding.choice)?;
        let action = logged_action(proposal, &deciding.choice, &words);
        let decision = Decision {
            date: &deciding.at,
            branch,
            action,
        };
        store.append_review_decision(work.path(), &decision, &proposal.id)?;
        remember_outcome(store, work, branch, (proposal, &deciding));
        if let (CloseDecision::Accept { edited }, Some(change)) =
            (&deciding.choice, &proposal.voice)
        {
            let text = edited.as_deref().unwrap_or(&proposal.replacement);
            voice::log_accepted(
                store,
                work,
                change,
                text,
                &deciding.at[..10.min(deciding.at.len())],
            )?;
        }
        match deciding.choice {
            CloseDecision::Accept { edited } => {
                proposal.edited = edited.filter(|text| *text != proposal.replacement);
                proposal.status = CloseStatus::Accepted;
            }
            CloseDecision::Reject { .. } => proposal.status = CloseStatus::Rejected,
        }
        self.save(store)
    }
}

/// What the file a proposal writes holds now: the voice's, the practice log's or the work's own.
fn read_decided(work: &Directory, proposal: &CloseProposal) -> io::Result<Vec<u8>> {
    match (&proposal.voice, proposal.kind) {
        (Some(change), _) => voice::read_target(work, change),
        (None, CloseKind::Practice) => voice::space_of(work)?.read(Path::new(&proposal.target)),
        (None, _) => work.read(Path::new(&proposal.target)),
    }
}

/// The words an accepted proposal put in its file, with the breaks of that file: the history repeats those
/// bytes. Nothing for one that was rejected.
fn written_words(
    work: &Directory,
    proposal: &CloseProposal,
    choice: &CloseDecision,
) -> io::Result<String> {
    let CloseDecision::Accept { edited } = choice else {
        return Ok(String::new());
    };
    let file = read_decided(work, proposal)?;
    let words = edited.as_deref().unwrap_or(&proposal.replacement);
    Ok(with_breaks_of(&String::from_utf8_lossy(&file), words))
}

fn logged_action<'a>(
    proposal: &'a CloseProposal,
    choice: &'a CloseDecision,
    written: &'a str,
) -> Action<'a> {
    match choice {
        CloseDecision::Accept { edited } => Action::AcceptClose {
            proposal_id: &proposal.id,
            target: &proposal.target,
            quote: &proposal.quote,
            proposal: written,
            original_proposal: edited
                .as_ref()
                .filter(|text| **text != proposal.replacement)
                .map(|_| proposal.replacement.as_str()),
            edited: edited
                .as_ref()
                .is_some_and(|text| *text != proposal.replacement),
            proposed_by: CommentAuthor::Ai,
            provider: "claude",
            decided_by: CommentAuthor::Author,
        },
        CloseDecision::Reject { reason } => Action::RejectClose {
            proposal_id: &proposal.id,
            target: &proposal.target,
            quote: &proposal.quote,
            proposal: &proposal.replacement,
            proposed_by: CommentAuthor::Ai,
            provider: "claude",
            decided_by: CommentAuthor::Author,
            reason: reason.as_deref().filter(|reason| !reason.trim().is_empty()),
        },
    }
}

/// Writes down that the author accepted, edited or rejected a proposal of the close (proposal:decided).
fn remember_outcome(
    store: &mut Store,
    work: &Directory,
    branch: &str,
    (proposal, deciding): (&CloseProposal, &Deciding),
) {
    use crate::store::outcomes::{Verdict, decided};
    let outcome = match &deciding.choice {
        CloseDecision::Accept { edited: Some(text) } if *text != proposal.replacement => {
            Decided::Edited
        }
        CloseDecision::Accept { .. } => Decided::Accepted,
        CloseDecision::Reject { .. } => Decided::Rejected,
    };
    let label = if proposal.voice.is_some() {
        "voz"
    } else {
        proposal.kind.word()
    };
    decided(
        store,
        work,
        &deciding.at,
        &Verdict {
            kind: "close",
            label,
            outcome,
            id: &proposal.id,
            part: Some(branch),
            quote: &proposal.quote,
            proposed: &proposal.replacement,
        },
    );
}

#[cfg(test)]
mod tests {

    use crate::base::error::EngineError;
    use crate::store::Directory;
    use crate::store::Store;

    use crate::team::closing::run::Change;
    use crate::team::payload::CloseDecision;

    type Test = Result<(), Box<dyn std::error::Error>>;

    const ROOT: &str = "roots/characters/iris.md";

    const FARO: (&str, &str) = ("Iris guarda el farol en casa.", "Iris ha perdido el farol.");

    const BARCA: (&str, &str) = ("Nora no sospecha de ella.", "Nora ya sospecha de ella.");

    /// A close with one card for each change of `body`, and the way to accept or write in the root.
    struct Close {
        folder: tempfile::TempDir,
        work: Directory,
        store: Store,
        ids: Vec<String>,
    }

    impl Close {
        fn of(body: &str, changes: &[(&str, &str)]) -> Result<Self, Box<dyn std::error::Error>> {
            let source = format!("---\ntype: Character\ntitle: Iris\n---\n\n{body}");
            Self::over(&source, changes)
        }

        fn over(
            source: &str,
            changes: &[(&str, &str)],
        ) -> Result<Self, Box<dyn std::error::Error>> {
            let folder = tempfile::tempdir()?;
            std::fs::create_dir_all(folder.path().join("roots/characters"))?;
            std::fs::write(folder.path().join(ROOT), source)?;
            let work = Directory::open(folder.path())?;
            let mut store = Store::default();
            let mut ids = Vec::new();
            for (quote, replacement) in changes {
                let change = Change {
                    path: ROOT.to_owned(),
                    quote: (*quote).to_owned(),
                    replacement: (*replacement).to_owned(),
                    note: None,
                };
                let mut record = super::Record::read(&work, "part.md")?;
                ids.push(record.propose(&mut store, &work, change, &[])?);
            }
            Ok(Self {
                folder,
                work,
                store,
                ids,
            })
        }

        fn accept(&mut self, at: usize) -> Result<(), EngineError> {
            super::Record::read(&self.work, "part.md")?.decide(
                &mut self.store,
                &self.work,
                "part.md",
                &self.ids[at],
                CloseDecision::Accept { edited: None },
                "2026-12-23T23:29:00Z".to_owned(),
            )
        }

        fn text(&self) -> std::io::Result<String> {
            std::fs::read_to_string(self.folder.path().join(ROOT))
        }

        fn write(&self, from: &str, to: &str) -> std::io::Result<()> {
            std::fs::write(
                self.folder.path().join(ROOT),
                self.text()?.replacen(from, to, 1),
            )
        }
    }

    #[test]
    fn e134_accepting_a_close_adds_no_key_to_a_root_that_is_there() -> Test {
        for front in [
            "type: Character\r\n# hers\r\ntitle: Iris\r\n",
            "type: Character\r\ntitle: Iris\r\nx-vivarium-role: Vigía\r\n",
            "type: Character\r\ntitle: Iris\r\nx-vivarium-properties: []\r\n",
        ] {
            let source = format!("---\r\n{front}---\r\n\r\nIris mira el faro.\r\n");
            let mut close = Close::over(&source, &[("el faro", "la barca")])?;
            close.accept(0)?;
            let stamp = "verified: { by: \"human:author\", at: \"2026-12-23\" }\r\n";
            let wanted = source.replace("el faro", "la barca");
            assert_eq!(close.text()?.replacen(stamp, "", 1), wanted);
        }
        Ok(())
    }

    /// The assistant writes its lines with a bare newline, and the file may break them otherwise.
    #[test]
    fn a_change_of_several_lines_takes_the_line_breaks_of_its_file() -> Test {
        let source = "---\r\ntype: Character\r\ntitle: Iris\r\n---\r\n\r\nIris mira el faro.\r\n";
        let change = ("el faro.", "el faro.\n\nNora la ve.");
        let mut close = Close::over(source, &[change])?;
        close.accept(0)?;
        let text = close.text()?;
        assert_eq!(
            text.matches('\n').count(),
            text.matches("\r\n").count(),
            "{text:?}"
        );
        let log = std::fs::read_to_string(close.folder.path().join(".vivarium/decisions.jsonl"))?;
        let written = r#""proposal":"el faro.\r\n\r\nNora la ve.""#;
        assert!(
            log.contains(written),
            "the history repeats what was written: {log}"
        );
        Ok(())
    }

    /// Accepting one change of a root changes the text around the others: they are still accepted.
    #[test]
    fn every_change_of_one_root_can_be_accepted_one_after_the_other() -> Test {
        for body in [
            format!("{} {}\n", FARO.0, BARCA.0),
            format!(
                "## Hechos\n\n{}\n\n{}\n\n## Notas\n\nNada.\n",
                FARO.0, BARCA.0
            ),
        ] {
            for order in [[0, 1], [1, 0]] {
                let mut close = Close::of(&body, &[FARO, BARCA])?;
                close.accept(order[0])?;
                close.accept(order[1])?;
                let text = close.text()?;
                assert!(text.contains(FARO.1) && text.contains(BARCA.1), "{text}");
                assert!(!text.contains(FARO.0) && !text.contains(BARCA.0), "{text}");
            }
        }
        Ok(())
    }

    /// The author writes beside the quoted words, or under a heading of hers before them: they are where they were.
    #[test]
    fn a_change_stands_when_she_writes_around_the_words_it_quotes() -> Test {
        let body = format!("## Hechos\n\n{}\n", BARCA.0);
        for (from, to) in [
            ("## Hechos\n\n", "## Hechos\n\nLlueve en el puerto. "),
            ("## Hechos", "## Antes\n\nLlueve.\n\n## Hechos"),
        ] {
            let mut close = Close::of(&body, &[BARCA])?;
            close.write(from, to)?;
            close.accept(0)?;
            let text = close.text()?;
            assert!(text.contains(to) && text.contains(BARCA.1), "{text}");
        }
        Ok(())
    }

    /// Words that changed, that are said twice or in another section, or too few to say which they are: the
    /// change is not made and the root stays as she left it.
    #[test]
    fn a_change_does_not_stand_when_its_words_may_be_others() -> Test {
        let body = format!("## Hechos\n\n{} Hoy no.\n\n## Notas\n\nNada.\n", BARCA.0);
        let again = format!("Nada. {}", BARCA.0);
        for (change, from, to) in [
            (BARCA, "sospecha de", "se fía de"),
            (BARCA, "Nada.", again.as_str()),
            (BARCA, "Hechos", "Otros\n\nUno.\n\n## Más"),
            (("Hoy no.", "Hoy sí."), "Nora", "Theo"),
        ] {
            let mut close = Close::of(&body, &[change])?;
            close.write(from, to)?;
            let left = close.text()?;
            let refused = close.accept(0);
            assert!(
                matches!(refused, Err(EngineError::ExternalEditConflict)),
                "{from} → {to}: {refused:?}"
            );
            assert_eq!(close.text()?, left);
        }
        Ok(())
    }

    /// The run that sees it was wrong takes its proposal back. Once it has ended, they are hers to decide.
    #[test]
    fn a_run_takes_back_only_a_waiting_proposal_and_only_while_it_goes_on() -> Test {
        let mut close = Close::of(&format!("{} {}\n", FARO.0, BARCA.0), &[FARO, BARCA])?;
        let mut record = super::Record::read(&close.work, "part.md")?;
        assert!(record.withdraw(&mut close.store, "another").is_err());
        record.withdraw(&mut close.store, &close.ids[0])?;
        let mut left = super::Record::read(&close.work, "part.md")?;
        assert_eq!(left.ids(), [close.ids[1].clone()].into());
        close.accept(1)?;
        left = super::Record::read(&close.work, "part.md")?;
        assert!(left.withdraw(&mut close.store, &close.ids[1]).is_err());
        let mut ended = Close::of(&format!("{}\n", FARO.0), &[FARO])?;
        let mut record = super::Record::read(&ended.work, "part.md")?;
        record.prepare(&mut ended.store)?;
        assert!(record.withdraw(&mut ended.store, &ended.ids[0]).is_err());
        Ok(())
    }

    #[test]
    fn a_close_names_who_proposed_only_what_its_run_added() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut close = Close::of("Nora enciende el faro.", &[("enciende", "apaga")])?;
        let mut record = super::Record::read(&close.work, "part.md")?;
        let before = record.ids();
        let change = Change {
            path: ROOT.to_owned(),
            quote: "faro".to_owned(),
            replacement: "farol".to_owned(),
            note: None,
        };
        record.propose(&mut close.store, &close.work, change, &[])?;
        record.sign(&before, "Codex");
        let by = record.proposals().unwrap_or_default();
        let by = by.iter().map(|one| one.by.as_deref()).collect::<Vec<_>>();
        assert_eq!(by, [None, Some("Codex")]);
        Ok(())
    }
}
