use std::path::Path;
use std::sync::Arc;

use crate::base::error::EngineError;
use crate::engine::{Engine, lock_state};
use crate::kit::{self, default_root_types, templates};
use crate::store;
use crate::team::api::room::Runs;
use crate::team::chat::DeletedChat;
use crate::team::event::Tell;
use crate::team::runs::Queue;
use crate::team::{review, tools};
use crate::writing::api::block_move::MovedBlocks;
use crate::writing::comments;

#[cfg(all(debug_assertions, feature = "e2e-webdriver"))]
use crate::team::assistants;

#[derive(Default)]
pub(crate) struct WorkServer {
    pub(crate) runs: Runs,
    /// The preference runs that wait for the run that is active to end.
    pub(crate) queue: Queue,
    /// The conversation the author deleted last, with its bytes, while she may still take it back.
    pub(crate) deleted_chat: Option<DeletedChat>,
    /// The blocks the author moved to another file last, with both files' bytes, while she may still take it back.
    pub(crate) moved_blocks: Option<MovedBlocks>,
    pub(crate) vivarium: Option<tools::Vivarium>,
    pub(crate) work_id: Option<String>,
    /// Whether a phone's request opened the work served: no window of the desktop shows it.
    pub(crate) for_phone: bool,
    pub(crate) opening: Option<(String, store::Directory)>,
    #[cfg(any(test, all(debug_assertions, feature = "e2e-webdriver")))]
    pub(crate) test_server: Option<tools::Running>,
}

impl WorkServer {
    /// Whether the author has this work open, or is opening it.
    pub(crate) fn has(&self, work_id: &str) -> bool {
        self.work_id.as_deref() == Some(work_id) || self.opens(work_id)
    }

    fn opens(&self, work_id: &str) -> bool {
        self.opening
            .as_ref()
            .is_some_and(|(opening, _)| opening == work_id)
    }
}

impl Engine {
    /// The way to say what the team does, for a run to keep: it holds nothing of the engine but its channel.
    pub(crate) fn team_tells(&self) -> Tell {
        let events = self.events.clone();
        std::sync::Arc::new(move |event| {
            let _ = events.send(event.into());
        })
    }

    /// Starts serving a prepared work after the workspace has opened it.
    pub fn serve_work(&self, work_id: &str) {
        // The one served until now may have been a phone's, and nothing goes on over it. A folder being brought in is of the space.
        let mut server = self.once_ended(|server| {
            if server.opens(work_id) {
                server.runs.stop_served();
            }
        });
        let Some((id, work)) = server.opening.take_if(|(id, _)| id == work_id) else {
            return;
        };
        *server = WorkServer {
            runs: server.runs.leave_work(),
            ..WorkServer::default()
        };
        self.programs.close_chats_except(Some(work_id));
        self.put_in_service(&mut server, id, work, false);
        #[cfg(all(debug_assertions, feature = "e2e-webdriver"))]
        {
            server.test_server = None;
            if std::env::var_os("VIVARIUM_DEBUG_MCP_AGENT").is_some() {
                server.test_server = server.vivarium.clone().and_then(tools::start);
                if let Some(running) = &server.test_server {
                    assistants::launch(running.address, &running.token);
                }
            }
        }
        drop(server);
        self.offer_left_over(work_id);
    }

    pub(crate) fn put_in_service(
        &self,
        server: &mut WorkServer,
        id: String,
        work: store::Directory,
        for_phone: bool,
    ) {
        server.work_id = Some(id.clone());
        server.for_phone = for_phone;
        server.vivarium = self.work_tools(id, work);
    }

    pub(crate) fn work_tools(&self, id: String, work: store::Directory) -> Option<tools::Vivarium> {
        if !work.is_current() {
            return None;
        }
        let state = Arc::downgrade(&self.state);
        let write = Arc::new(
            move |work: &store::Directory,
                  file: &Path,
                  proposals: &[comments::Proposal<'_>],
                  scope: Option<&review::Scope>| {
                let state = state
                    .upgrade()
                    .ok_or_else(|| EngineError::Invalid("the engine is closing".to_owned()))?;
                let mut state = lock_state(&state);
                let _files = store::review::lock_at(work)?;
                let branch = file
                    .strip_prefix(work.path())
                    .map_err(std::io::Error::other)?;
                if !work.is_current() || scope.is_some_and(|scope| !scope.permits_write(branch)) {
                    return Err(EngineError::Invalid(
                        "the branch is outside the active review".to_owned(),
                    ));
                }
                comments::propose(&mut state.store, work, file, proposals)
            },
        );
        let kit = Arc::new(self.work_kit(work.path()).into_owned());
        // A work that names no kit is read as the default one, as its tree is.
        let kinds = kit::of_work(work.path())
            .map_or(default_root_types(), |data| data.root_types.as_slice());
        let story = tools::StoryHost {
            voice_kind: self.voice_kind_for(work.path()).clone(),
            root_types: templates::root_types(work.path(), kinds).into(),
            zone: self.zone.get().copied(),
        };
        tools::Vivarium::new(id, work, kit, self.team_tells(), self.now.clone(), write)
            .map(|tools| tools.with_story(story))
    }

    /// The tools of a run in no work: on a document of her space, or on a folder she is bringing in.
    pub(crate) fn tools_apart(
        &self,
        directory: store::Directory,
    ) -> Result<tools::Vivarium, EngineError> {
        tools::Vivarium::apart_from_a_work(
            directory,
            self.kit.clone(),
            self.team_tells(),
            self.now.clone(),
        )
        .ok_or_else(|| EngineError::Invalid("the tools could not be made".to_owned()))
    }
}
