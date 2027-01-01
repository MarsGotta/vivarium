//! Bringing a folder in for a paired phone: each step is answered with the very engine functions the desktop's bring-in
//! commands call.

use std::path::PathBuf;
use std::thread;

use crate::base::error::EngineError;
use crate::bring_in::migration;
use crate::engine::Engine;
use crate::phone::ai::{guard, remember, seen};
use crate::phone::bring_in::{asked_as, refusal, stage_word, value};
use crate::phone::host::ai::AiContext;
use crate::phone::host::bring_in::{Asking, BringInCall, BringInReply};

impl Engine {
    /// Answers one step of a phone's bringing in of a folder of the Mac's space.
    #[must_use]
    pub(crate) fn serve_phone_bring_in(
        &self,
        context: &AiContext<'_>,
        call: BringInCall,
    ) -> BringInReply {
        let _here = match self.about_this_space(context.space) {
            Ok(held) => held,
            Err(reason) => return BringInReply::refused(reason),
        };
        let answered = match call {
            BringInCall::Offers => {
                value(&self.migration_offers()).map(|offers| BringInReply::Offers { offers })
            }
            BringInCall::View { folder } => self.phone_bring_in_view(&folder),
            BringInCall::Propose { id, folder } => self.phone_propose(context, &id, &folder),
            BringInCall::ConflictTexts { folder, path } => {
                self.phone_conflict_texts(&folder, &path)
            }
            BringInCall::Apply { folder } => self.phone_apply(&folder),
            BringInCall::Undo { folder } => self
                .undo_migration(&folder)
                .map(|kept| BringInReply::Undone { kept }),
            decision => self
                .decided_for_phone(decision)
                .and_then(|folder| self.phone_bring_in_view(&folder)),
        };
        answered.unwrap_or_else(|error| refusal(&error))
    }

    /// The folder as the bring-in screens draw it, and how the request for its proposal stands.
    fn phone_bring_in_view(&self, folder: &str) -> Result<BringInReply, EngineError> {
        let migration = value(&self.migration(folder)?)?;
        let key = (self.root()?, folder.to_owned());
        let asking = guard(&self.phone_ai.proposals)
            .get(&key)
            .map(|known| known.asking.clone())
            .unwrap_or_default();
        Ok(BringInReply::View { migration, asking })
    }

    fn phone_conflict_texts(&self, folder: &str, path: &str) -> Result<BringInReply, EngineError> {
        let texts = value(&self.migration_conflict_texts(folder, path)?)?;
        Ok(BringInReply::Texts { texts })
    }

    fn phone_apply(&self, folder: &str) -> Result<BringInReply, EngineError> {
        let problem = self.apply_migration(folder)?.map(|problem| value(&problem));
        Ok(BringInReply::Applied {
            problem: problem.transpose()?,
        })
    }

    /// Carries out a decision of the proposal, as the desktop's command does, and says which folder it was about.
    fn decided_for_phone(&self, call: BringInCall) -> Result<String, EngineError> {
        match call {
            BringInCall::Group {
                folder,
                kind,
                decision,
            } => self
                .decide_migration_group(&folder, kind, decision)
                .map(|()| folder),
            BringInCall::File {
                folder,
                path,
                decision,
            } => self
                .decide_migration_file(&folder, &path, decision)
                .map(|()| folder),
            BringInCall::Conflict {
                folder,
                path,
                choice,
            } => self
                .decide_migration_conflict(&folder, &path, choice)
                .map(|()| folder),
            BringInCall::Correct {
                folder,
                id,
                name,
                label,
            } => self
                .correct_migration_item(&folder, &id, &name, label)
                .map(|()| folder),
            BringInCall::Kind { folder, id, kind } => {
                self.set_migration_kind(&folder, &id, kind).map(|()| folder)
            }
            BringInCall::Published { folder, id, day } => self
                .set_migration_published(&folder, &id, day)
                .map(|()| folder),
            BringInCall::Title { folder, title } => {
                self.set_migration_title(&folder, &title).map(|()| folder)
            }
            _ => Err(EngineError::Invalid("not a decision".to_owned())),
        }
    }

    /// Starts the run that proposes, in the background: it may take minutes, and the phone reads how it stands with the view.
    /// A request the Mac already has, or one for a folder whose proposal is being asked, starts nothing new.
    fn phone_propose(
        &self,
        context: &AiContext<'_>,
        id: &str,
        folder: &str,
    ) -> Result<BringInReply, EngineError> {
        let root = self.root()?;
        migration::folder_dir(&root, folder)?;
        let key = (root, folder.to_owned());
        let mut known = guard(&self.phone_ai.proposals);
        let earlier = known.get(&key);
        // The Mac may have quit since it took the request, so it also looks at what it wrote down.
        if earlier.is_some_and(|earlier| earlier.id == id || earlier.asking.running)
            || seen(context.folder, id).is_some()
        {
            return Ok(BringInReply::Started { repeated: true });
        }
        self.will_have_room()?;
        let running = Asking {
            running: true,
            ended: None,
        };
        known.insert(key.clone(), asked_as(id, running));
        drop(known);
        let engine = self.clone();
        let asked = id.to_owned();
        thread::Builder::new()
            .name("vivarium-phone-proposal".to_owned())
            .spawn(move || engine.propose_and_note(&key, &asked))?;
        remember(context.folder, id, "proposal");
        Ok(BringInReply::Started { repeated: false })
    }

    fn propose_and_note(&self, key: &(PathBuf, String), id: &str) {
        let ended = match self.run_migration_proposal(&key.1) {
            Ok(stage) => stage_word(stage),
            Err(error) => error.phone_word().to_owned(),
        };
        let finished = Asking {
            running: false,
            ended: Some(ended),
        };
        guard(&self.phone_ai.proposals).insert(key.clone(), asked_as(id, finished));
    }
}
