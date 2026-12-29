//! What the author does to a root besides editing it: relate two roots, retire one and bring it
//! back, give a root without a type its type, ask the AI to fill a new one, and see what is waiting
//! for a decision on it or what it knows.

use std::path::{Path, PathBuf};

use vivarium_core::RootHeader;

use super::conversation_note::ai_name;
use super::{Engine, lock};
use crate::error::EngineError;
use crate::index::{RootKnowledge, read_knowledge};
use crate::payload::RootType;
use crate::payload::{CloseStatus, RootView};
use crate::roots::{
    self, ChatRootProposal, CloseRootProposal, NewRelation, RootFill, RootProposals,
    proposals::Record,
};
use crate::settings::Task;
use crate::store::{Moment, Outcome};
use crate::{ChatDecision, store, tree};

impl Engine {
    /// The relationships a root is a member of, from the files of the relationships alone (no map is built): each with the
    /// other member and the label it is drawn with.
    ///
    /// # Errors
    /// If the work is not there.
    pub fn root_relations(
        &self,
        work_id: &str,
        root_id: &str,
    ) -> Result<Vec<crate::payload::RootRelation>, EngineError> {
        let work = self.work(work_id)?;
        let directory = store::Directory::open(&work)?;
        let Some(config) = crate::kit::preparation(self.kit_for(&work)) else {
            return Ok(Vec::new());
        };
        let mut found: Vec<_> =
            roots::relation_pairs(&directory, &self.root_types_for(&work), &config)
                .into_iter()
                .filter_map(|(id, members)| {
                    let relation = crate::index::Relation::new(&id, &members)?;
                    let other = relation.members.iter().find(|member| *member != root_id)?;
                    relation
                        .members
                        .iter()
                        .any(|member| member == root_id)
                        .then(|| {
                            let label = directory
                                .read(Path::new(&id))
                                .ok()
                                .and_then(|bytes| String::from_utf8(bytes).ok())
                                .and_then(|text| {
                                    RootHeader::read(
                                        vivarium_core::split(&roots::seen_file(&text)).front,
                                    )?
                                    .text(&config.relationship_label)
                                    .map(|label| label.trim().to_owned())
                                })
                                .filter(|label| !label.is_empty());
                            crate::payload::RootRelation {
                                relation_id: id.clone(),
                                other_id: other.clone(),
                                label,
                            }
                        })
                })
                .collect();
        found.sort_by(|a, b| a.other_id.cmp(&b.other_id));
        Ok(found)
    }

    /// Makes the relationship between two roots with a label, or opens the one the pair has.
    ///
    /// # Errors
    /// If the roots are the same or cannot be related, or the relationship cannot be written.
    pub fn create_relation(
        &self,
        work_id: &str,
        first: &str,
        second: &str,
        label: &str,
        date: &str,
    ) -> Result<NewRelation, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let config = crate::kit::preparation(self.kit_for(&work))
            .filter(|config| !config.relationship_members.is_empty())
            .ok_or_else(|| EngineError::Invalid("this kit has no relationships".to_owned()))?;
        let _files = store::review::lock(&work)?;
        let types = &self.root_types_for(&work);
        let (root, existing) = roots::create_relation(
            &mut state.store,
            &work,
            types,
            &config,
            (first, second),
            label,
            date,
        )?;
        let view = root.view(types);
        state.open_root = Some(root);
        drop(_files);
        drop(state);
        if !existing {
            self.refresh_mentions(&work, work_id);
        }
        Ok(NewRelation { view, existing })
    }

    /// Marks a root obsolete: the file stays, and the root leaves mentions, the map and the metrics.
    /// With a replacement, the old root points to it and opens as it.
    ///
    /// # Errors
    /// If the root changed since the author saw it, is already obsolete, or its header cannot be edited.
    pub fn deprecate_root(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
        replacement: Option<&str>,
    ) -> Result<RootView, EngineError> {
        let replacement = replacement.map(|target| format!("/{target}"));
        self.change_root(work_id, id, base, |front| {
            RootHeader::read(front)?.deprecated(replacement.as_deref())
        })
    }

    /// Brings an obsolete root back to the status it had.
    ///
    /// # Errors
    /// If the root changed since the author saw it, is not obsolete, or its header cannot be edited.
    pub fn reactivate_root(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
    ) -> Result<RootView, EngineError> {
        self.change_root(work_id, id, base, |front| {
            RootHeader::read(front)?.reactivated()
        })
    }

    /// Changes how a root goes to the editorial team: in every turn, only when the open part names it, or
    /// never. Only that field of the header changes.
    ///
    /// # Errors
    /// If the root changed since the author saw it or its header cannot be edited.
    pub fn set_root_context(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
        context: crate::payload::RootContext,
    ) -> Result<RootView, EngineError> {
        self.change_root(work_id, id, base, |front| {
            RootHeader::read(front)?.with_context(context.word())
        })
    }

    /// Changes the picture, the cover or the gallery of a root: only that field of the header changes, and
    /// only to a file the root already keeps in its own media folder (copy it in first).
    ///
    /// # Errors
    /// If the root changed since the author saw it, the file is not one of this root's media, or its
    /// header cannot be edited.
    pub fn edit_root_media(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
        edit: &crate::roots::RootMediaEdit,
    ) -> Result<RootView, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let directory = store::Directory::open(&work)?;
        let mut root = roots::OpenRoot::read(&work, id)?;
        let owner = root.id().to_owned();
        let mut refused = None;
        let view = root.change_front(
            &mut state.store,
            &self.root_types_for(&work),
            base,
            |front| {
                roots::apply_media(&directory, &owner, front, edit)
                    .map_err(|error| refused = Some(error))
                    .ok()
            },
        );
        let view = view.map_err(|error| refused.unwrap_or(error))?;
        state.open_root = Some(root);
        Ok(view)
    }

    /// Deletes a root: its file goes, and the version history keeps a copy. What it was saved as is put
    /// in a version first, and the deletion is a version of its own.
    ///
    /// # Errors
    /// If the root changed since the author saw it, is not a root of the work, the space keeps no
    /// versions, or the store cannot complete it. Nothing is deleted then.
    pub fn delete_root(&self, work_id: &str, id: &str, base: &str) -> Result<(), EngineError> {
        self.keep_root_copy(work_id, id, base)?;
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let directory = store::Directory::open(&work)?;
        let files = store::review::lock_at(&directory)?;
        roots::delete(&mut state.store, &directory, id, base)?;
        if state.open_root.as_ref().is_some_and(|root| root.id() == id) {
            state.open_root = None;
        }
        drop(files);
        drop(state);
        self.version(Moment::Now);
        self.refresh_mentions(&work, work_id);
        Ok(())
    }

    /// Puts the root, as it is saved, in a version before it is deleted.
    fn keep_root_copy(&self, work_id: &str, id: &str, base: &str) -> Result<(), EngineError> {
        {
            let mut state = lock(&self.state);
            let work = state.work(work_id)?;
            let directory = store::Directory::open(&work)?;
            let _files = store::review::lock_at(&directory)?;
            let bytes = roots::removal(&directory, id, base)?;
            if !store::keeps(state.root()?) {
                return Err(EngineError::Invalid(
                    "this space keeps no versions, so nothing is deleted".to_owned(),
                ));
            }
            state
                .store
                .keep_copies(&directory, &[(PathBuf::from(id), bytes)]);
        }
        match self.version(Moment::Now) {
            Outcome::Failed => Err(EngineError::SaveFailed(
                "a copy could not be put in the history".to_owned(),
            )),
            _ => Ok(()),
        }
    }

    /// Gives a root whose header names no type the type the author chose, keeping every other byte.
    ///
    /// # Errors
    /// If the type is not the kit's, the root changed since the author saw it, or it has a type.
    pub fn set_root_type(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
        type_id: &str,
    ) -> Result<RootView, EngineError> {
        let work = self.work(work_id)?;
        let kind = self.root_type(&work, type_id)?.id.clone();
        self.change_root(work_id, id, base, |front| {
            RootHeader::with_type(front, &kind)
        })
    }

    fn change_root(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
        edit: impl FnOnce(&str) -> Option<String>,
    ) -> Result<RootView, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let mut root = roots::OpenRoot::read(&work, id)?;
        let view = root.change_front(&mut state.store, &self.root_types_for(&work), base, edit)?;
        state.open_root = Some(root);
        drop(_files);
        drop(state);
        self.refresh_mentions(&work, work_id);
        Ok(view)
    }

    /// What the AI proposes for a root the author is creating. Nothing is written: the author
    /// reads it in the form and creates the root, or does not.
    ///
    /// # Errors
    /// If no AI is available, she stops it, or its reply is not usable.
    pub async fn fill_root(
        &self,
        work_id: &str,
        type_id: &str,
        name: &str,
    ) -> Result<RootFill, EngineError> {
        if name.trim().is_empty() {
            return Err(EngineError::Invalid("a root needs a name".to_owned()));
        }
        // The fill is one run at a time, with the tool chosen for the conversations.
        let _running = {
            let mut server = lock(&self.server);
            // What she starts comes first: a preference run in progress steps aside and waits for it.
            server.yield_lessons();
            if self.claude.stopping() || server.agent_active() {
                return Err(EngineError::Invalid(
                    "another editorial run is active".to_owned(),
                ));
            }
            Filling::start(&server.filling)
        };
        let (kind, prompt, work) = self.fill_asked(work_id, type_id, name)?;
        let model = self.model_for_work(Task::Chat, &work)?;
        let agent = self.noted_agent(model, &work, "root fill");
        let asked = (prompt, crate::ai::one_turn::ROOT_FILL);
        let reply = self.claude.one_turn(agent, asked).await?;
        Ok(roots::clean_fill(&kind, reply))
    }

    /// The kind of the root she is creating, what the AI is asked about it and the work it is in.
    fn fill_asked(
        &self,
        work_id: &str,
        type_id: &str,
        name: &str,
    ) -> Result<(RootType, String, store::Directory), EngineError> {
        let state = lock(&self.state);
        let path = state.work(work_id)?;
        let work = store::Directory::open(&path)?;
        let kind = self.root_type(&path, type_id)?;
        let catalogue = roots::catalogue(&path, &self.root_types_for(&path))?;
        let others: Vec<_> = catalogue
            .roots
            .iter()
            .filter(|root| !root.malformed && !root.deprecated)
            .map(|root| (root.type_id.clone(), root.name.clone()))
            .collect();
        let branches = tree::scan_open(&work, &self.work_kit(&path));
        let passages = roots::passages(&work, &branches, name);
        let prompt = roots::fill_prompt(&kind, name, &others, &passages);
        Ok((kind, prompt, work))
    }

    /// Stops the fill of a root that is under way.
    pub fn stop_fill(&self) {
        self.claude.cancel_fill();
    }

    /// The proposals of the AI for a root that the author has not decided: those of the chat and
    /// those of the close of a part. Deciding one is the same decision it is where it came from.
    ///
    /// # Errors
    /// If the work is not open.
    pub fn root_proposals(
        &self,
        work_id: &str,
        root_id: &str,
    ) -> Result<RootProposals, EngineError> {
        let path = self.work(work_id)?;
        let work = store::Directory::open(&path)?;
        let kit = self.work_kit(&path);
        let nodes = tree::scan_open(&work, &kit);
        let published = |branch: &str| {
            nodes
                .iter()
                .find(|node| node.id == branch)
                .is_some_and(|node| node.firm)
        };
        let mut found = RootProposals::default();
        for conversation in self.conversations(work_id).unwrap_or_default() {
            for turn in &conversation.turns {
                let open = turn
                    .proposals
                    .iter()
                    .filter(|item| item.status == ChatDecision::Open && item.target == root_id);
                found.chat.extend(open.map(|proposal| ChatRootProposal {
                    conversation_id: conversation.id.clone(),
                    proposal: proposal.clone(),
                    part: turn.part().map(str::to_owned),
                    by: ai_name(turn).to_owned(),
                    draft: turn.part().is_some_and(|part| !published(part)),
                }));
            }
        }
        let _files = store::review::lock_at(&work)?;
        found.close.extend(Self::close_proposals(
            &kit, &work, &nodes, root_id, &published,
        ));
        Ok(found)
    }

    fn close_proposals(
        kit: &vivarium_core::Kit,
        work: &store::Directory,
        nodes: &[tree::Node],
        root_id: &str,
        published: &dyn Fn(&str) -> bool,
    ) -> Vec<CloseRootProposal> {
        let mut found = Vec::new();
        for node in nodes
            .iter()
            .filter(|node| kit.is_publishable(&node.level.id))
        {
            let Ok(record) = Record::read(work, &node.id) else {
                continue;
            };
            let pending = record
                .proposals()
                .unwrap_or_default()
                .iter()
                .filter(|item| {
                    item.status == CloseStatus::Pending
                        && item.voice.is_none()
                        && item.target == root_id
                });
            found.extend(pending.map(|proposal| CloseRootProposal {
                branch_id: node.id.clone(),
                proposal: proposal.clone(),
                draft: !published(&node.id),
            }));
        }
        found
    }

    /// What the root knows at the end of each scope of the work, in the order of the work, or for a
    /// root others know, who knows it.
    ///
    /// # Errors
    /// If the work cannot be read.
    pub fn root_knowledge(
        &self,
        work_id: &str,
        root_id: &str,
    ) -> Result<Vec<RootKnowledge>, EngineError> {
        let (space, work) = {
            let state = lock(&self.state);
            (state.root()?.to_owned(), state.work(work_id)?)
        };
        let id = {
            let directory = store::Directory::open(&work)?;
            roots::live_id(&directory, root_id)
                .filter(|id| directory.read(Path::new(id)).is_ok())
                .ok_or_else(|| EngineError::NotFound(root_id.to_owned()))?
        };
        read_knowledge(&space, &work, self.kit_for(&work), &id)
    }
}

/// Marks the fill of a root as a run while it lasts.
struct Filling(std::sync::Arc<std::sync::atomic::AtomicBool>);

impl Filling {
    fn start(flag: &std::sync::Arc<std::sync::atomic::AtomicBool>) -> Self {
        flag.store(true, std::sync::atomic::Ordering::SeqCst);
        Self(flag.clone())
    }
}

impl Drop for Filling {
    fn drop(&mut self) {
        self.0.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}
