//! What the author does to a root besides editing it: relate two roots, retire one and bring it
//! back, give a root without a type its type, ask the AI to fill a new one, and see what is waiting
//! for a decision on it or what it knows.

use std::path::{Path, PathBuf};

use vivarium_core::RootHeader;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::kit;
use crate::kit::payload::RootType;
use crate::kit::templates::{root_type, root_types_of};
use crate::roots::payload::{RootContext, RootRelation, RootView};
use crate::roots::{self, NewRelation, RootFill, RootMediaEdit};
use crate::store::decisions::CloseStatus;
use crate::store::{self, Moment};
use crate::story::index::{Relation, RootKnowledge, read_knowledge};
use crate::team::assistants::{OneTurn, Task};
use crate::team::chat::{ChatDecision, ai_name};
use crate::team::closing::{ChatRootProposal, CloseRootProposal, Record, RootProposals};
use crate::tree;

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
    ) -> Result<Vec<RootRelation>, EngineError> {
        let work = self.work(work_id)?;
        let directory = store::Directory::open(&work)?;
        let Some(config) = kit::preparation(self.kit_for(&work)) else {
            return Ok(Vec::new());
        };
        let mut found: Vec<_> = roots::relation_pairs(&directory, &root_types_of(&work), &config)
            .into_iter()
            .filter_map(|(id, members)| {
                let relation = Relation::new(&id, &members)?;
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
                        RootRelation {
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

    /// Makes the relationship between two roots with a label, or finds the one the pair has.
    ///
    /// # Errors
    /// If the roots are the same or cannot be related, or the relationship cannot be written.
    pub fn create_relation(
        &self,
        work_id: &str,
        first: &str,
        second: &str,
        label: &str,
    ) -> Result<NewRelation, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let config = kit::preparation(self.kit_for(work.path()))
            .filter(|config| !config.relationship_members.is_empty())
            .ok_or_else(|| EngineError::Invalid("this kit has no relationships".to_owned()))?;
        let types = &root_types_of(work.path());
        let (root, existing) = roots::create_relation(
            &mut state.store,
            work.path(),
            types,
            &config,
            (first, second),
            label,
            &self.today(),
        )?;
        let view = root.view(types);
        let work = work.clone();
        drop(hold);
        if !existing {
            self.refresh_mentions(work.path(), work_id);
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
        context: RootContext,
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
        edit: &RootMediaEdit,
    ) -> Result<RootView, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let directory = store::Directory::open(work.path())?;
        let mut root = state.read_root(work.path(), id)?;
        let owner = root.id().to_owned();
        let mut refused = None;
        let view = root.change_front(
            &mut state.store,
            &root_types_of(work.path()),
            base,
            |front| {
                roots::apply_media(&directory, &owner, front, edit)
                    .map_err(|error| refused = Some(error))
                    .ok()
            },
        );
        let view = view.map_err(|error| refused.unwrap_or(error))?;
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
        Ok(view)
    }

    /// Deletes a root: its file goes, and the version history keeps a copy. What it was saved as is put
    /// in a version first, and the deletion is a version of its own.
    ///
    /// # Errors
    /// If the root changed since the author saw it, is not a root of the work, the space keeps no
    /// versions, or the store cannot complete it. Nothing is deleted then.
    pub fn delete_root(&self, work_id: &str, id: &str, base: &str) -> Result<(), EngineError> {
        self.keep_before_deleting(work_id, |_, directory| {
            Ok(vec![(
                PathBuf::from(id),
                roots::removal(directory, id, base)?,
            )])
        })?;
        let mut hold = self.hold(work_id)?;
        let (state, directory) = hold.parts();
        roots::delete(&mut state.store, directory, id, base)?;
        if state.open_root.as_ref().is_some_and(|root| root.id() == id) {
            state.open_root = None;
        }
        let directory = directory.clone();
        drop(hold);
        self.version(Moment::Now);
        self.refresh_mentions(directory.path(), work_id);
        Ok(())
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
        let kind = root_type(&work, type_id)?.id.clone();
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
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let mut root = state.read_root(work.path(), id)?;
        let view = root.change_front(&mut state.store, &root_types_of(work.path()), base, edit)?;
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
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
        let stop = self.programs.child_stop();
        let _running = self.room_for_a_run()?.runs.fill(stop.clone());
        let (kind, prompt, work) = self.fill_asked(work_id, type_id, name)?;
        let model = self.model_for_work(Task::Chat, &work)?;
        let assistant = self.noted_assistant(model, &work, "root fill");
        let asked = (prompt, OneTurn::RootFill(stop));
        let reply = self.programs.one_turn(assistant, asked).await?;
        Ok(roots::clean_fill(&kind, reply))
    }

    /// The kind of the root she is creating, what the AI is asked about it and the work it is in.
    fn fill_asked(
        &self,
        work_id: &str,
        type_id: &str,
        name: &str,
    ) -> Result<(RootType, String, store::Directory), EngineError> {
        let state = self.state();
        let path = state.work(work_id)?;
        let work = store::Directory::open(&path)?;
        let kind = root_type(&path, type_id)?;
        let catalogue = roots::catalogue(&path, &root_types_of(&path))?;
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
        lock(&self.server).runs.stop_fill();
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
        found
            .close
            .extend(close_proposals(&kit, &work, &nodes, root_id, &published));
        Ok(found)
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
            let state = self.state();
            (state.root()?.to_owned(), state.work(work_id)?)
        };
        let id = {
            let directory = store::Directory::open(&work)?;
            roots::live_id(&directory, root_id)
                .filter(|id| directory.read(Path::new(id)).is_ok())
                .ok_or_else(|| EngineError::NotFound(root_id.to_owned()))?
        };
        read_knowledge(&space, &work, &self.work_kit(&work), &id)
    }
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
