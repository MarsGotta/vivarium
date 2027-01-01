//! The appearances of the roots in the text: what the editor marks, where each root is named and what the author dismissed.

use std::sync::Arc;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::kit;
use crate::kit::templates::root_types_of;
use crate::roots::{self, RootNames};
use crate::store;
use crate::story::index::{
    DraftBranch, MentionDraft, MentionMark, Mentions, Relation, RelationScenes, RootMentions,
    TogetherMember, told_rich,
};
use crate::story::payload::FirstMention;
use crate::text::paragraphs::MentionParagraph;
use crate::text::payload::Block;

impl Engine {
    /// Finds appearances in changed editor paragraphs without saving any of the prose.
    ///
    /// # Errors
    /// If this is no longer the open branch or the work's roots cannot be read.
    pub fn branch_mentions(
        &self,
        work_id: &str,
        branch_id: &str,
        paragraphs: Vec<MentionParagraph>,
    ) -> Result<Vec<MentionMark>, EngineError> {
        let document = {
            let state = self.state();
            state
                .opened(work_id, branch_id)
                .map_err(|_| EngineError::NotFound(branch_id.to_owned()))?
                .document()
                .clone()
        };
        let work = lock(&self.mention_work)
            .clone()
            .filter(|work| work.id == work_id);
        let snapshot = work.as_ref().and_then(|work| work.snapshot());
        let paragraphs = told_rich(paragraphs, &document);
        Ok(snapshot.map_or_else(Vec::new, |mentions| {
            mentions.marks(branch_id, &paragraphs, &document)
        }))
    }

    /// Lists the appearances of a root in the current work.
    ///
    /// # Errors
    /// If the work or its root data cannot be read.
    pub fn root_mentions(
        &self,
        work_id: &str,
        root_id: &str,
        draft: Option<MentionDraft>,
    ) -> Result<RootMentions, EngineError> {
        let (space, work, base) = {
            let state = self.state();
            let base = draft.as_ref().and_then(|draft| {
                let open = state.opened(work_id, &draft.branch_id).ok();
                open.filter(|open| open.hash() == draft.revision)
                    .map(|open| open.document().clone())
            });
            (state.root()?.to_owned(), state.work(work_id)?, base)
        };
        let draft = draft
            .zip(base)
            .map(|(draft, document)| DraftBranch::new(draft, &document));
        self.refresh_mentions(&work, work_id);
        let names = self.root_names(&work)?;
        let opened = self.opened_work(&work)?;
        Mentions::read(&work, names)
            .map(|mentions| mentions.report(&space, &opened, root_id, draft.as_ref()))
    }

    /// Where each root is first named, reading the work once: what the reading order of the
    /// chronology goes by.
    ///
    /// # Errors
    /// If the work or its root data cannot be read.
    pub fn first_mentions(&self, work_id: &str) -> Result<Vec<FirstMention>, EngineError> {
        let (space, work) = {
            let state = self.state();
            (state.root()?.to_owned(), state.work(work_id)?)
        };
        self.refresh_mentions(&work, work_id);
        let names = self.root_names(&work)?;
        Mentions::read(&work, names)
            .map(|mentions| mentions.first_named(&space, &self.work_kit(&work)))
    }

    /// Lists the scenes where a relationship happens: the ones that name both of its members, by name
    /// or alias, in every part in reading order. A root that is not a relationship happens nowhere.
    ///
    /// # Errors
    /// If the work or its root data cannot be read.
    pub fn relation_scenes(
        &self,
        work_id: &str,
        root_id: &str,
    ) -> Result<RelationScenes, EngineError> {
        let (space, work) = {
            let state = self.state();
            (state.root()?.to_owned(), state.work(work_id)?)
        };
        self.refresh_mentions(&work, work_id);
        let directory = store::Directory::open(&work)?;
        let types = &root_types_of(&work);
        let catalogue = roots::catalogue(&work, types)?;
        let relation = roots::live_id(&directory, root_id)
            .zip(kit::preparation(self.kit_for(&work)))
            .and_then(|(id, config)| {
                roots::relation_pairs(&directory, types, &config)
                    .into_iter()
                    .find(|(found, _)| *found == id)
            })
            .and_then(|(id, members)| Relation::new(&id, &members));
        let Some(relation) = relation else {
            return Ok(RelationScenes::empty(Vec::new(), None));
        };
        let members = relation
            .members
            .iter()
            .map(|id| {
                let root = catalogue.roots.iter().find(|root| root.id == *id);
                TogetherMember {
                    id: id.clone(),
                    name: root.map_or_else(|| id.clone(), |root| root.name.clone()),
                    picture: root.and_then(|root| root.picture.clone()),
                }
            })
            .collect();
        let names = self.root_names(&work)?;
        Ok(Mentions::read(&work, names)?.together(
            &space,
            &self.work_kit(&work),
            &relation,
            members,
        ))
    }

    /// Reads the card for a preview without replacing the open root.
    ///
    /// # Errors
    /// If the work or root cannot be read.
    pub fn mention_preview(
        &self,
        work_id: &str,
        root_id: &str,
    ) -> Result<PreviewRoot, EngineError> {
        let work = self.work(work_id)?;
        let view = roots::OpenRoot::read(&work, root_id)?.view(&root_types_of(&work));
        let type_label = root_types_of(&work)
            .iter()
            .find(|kind| kind.id == view.summary.type_id)
            .map_or(view.summary.type_id, |kind| kind.label.clone());
        let prose = view
            .blocks
            .into_iter()
            .find_map(|block| match block {
                Block::Paragraph { runs, .. } => {
                    Some(runs.into_iter().map(|run| run.text).collect())
                }
                Block::Rich { .. } | Block::Media { .. } | Block::Fixed { .. } => None,
            })
            .unwrap_or_default();
        Ok(PreviewRoot {
            id: view.summary.id,
            picture: view.summary.picture,
            name: view.summary.name,
            type_label,
            status: view.status,
            prose,
        })
    }

    /// Remembers one dismissal at the editor's saved revision, through the store.
    ///
    /// # Errors
    /// If the occurrence disappeared, the revision changed, or the sidecar cannot be saved.
    pub fn dismiss_mention(
        &self,
        work_id: &str,
        branch_id: &str,
        revision: &str,
        mark: MentionMark,
    ) -> Result<(), EngineError> {
        let work = self.work(work_id)?;
        let names = Arc::new(RootNames::new(roots::catalogue(
            &work,
            &root_types_of(&work),
        )?));
        let directory = store::Directory::open(&work)?;
        self.save_dismissal(&directory, (work_id, branch_id, revision), names, &mark)?;
        self.refresh_mentions(&work, work_id);
        Ok(())
    }

    fn save_dismissal(
        &self,
        work: &store::Directory,
        editor: (&str, &str, &str),
        names: Arc<RootNames>,
        mark: &MentionMark,
    ) -> Result<(), EngineError> {
        let (work_id, branch_id, revision) = editor;
        let mut state = self.state();
        if state.work(work_id)? != work.path() {
            return Err(EngineError::ExternalEditConflict);
        }
        let _files = store::review::lock_at(work)?;
        let (open, store) = state
            .editing(work_id, branch_id)
            .map_err(|_| EngineError::ExternalEditConflict)?;
        open.stands_at(revision)?;
        Mentions::read_at(work.clone(), names)?.dismiss(store, branch_id, open.document(), mark)
    }
}

/// The readable parts of a root card used in the editor's preview.
#[derive(serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRoot {
    /// The root's id, which its picture's link is relative to.
    pub id: String,
    /// Its picture, relative to the root file, when it has one.
    pub picture: Option<String>,
    /// The root's title.
    pub name: String,
    /// Its type name from the kit.
    pub type_label: String,
    /// The root's status.
    pub status: Option<String>,
    /// Its first prose paragraph.
    pub prose: String,
}
