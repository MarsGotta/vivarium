use crate::base::assistants::{ClaudeStatus, CodexStatus, Connected, Model};
use crate::engine::{Engine, EngineEvent};
use crate::team::assistants::ModelCatalogue;
use crate::team::event::TeamEvent;

impl Engine {
    /// Passes on what Claude Code says of itself.
    pub(crate) fn hear_claude(&self) {
        let for_signs = self.events.clone();
        self.programs.tell_signs(move || {
            let _ = for_signs.send(EngineEvent::Team(TeamEvent::AgentHeard));
        });
        let for_stand_in = self.events.clone();
        self.programs.tell_stand_in(move || {
            let _ = for_stand_in.send(EngineEvent::Team(TeamEvent::ClaudeStandsIn));
        });
    }

    /// Checks the author's own Claude Code session through the CLI.
    pub async fn claude_status(&self) -> ClaudeStatus {
        self.programs.run(None).await
    }

    /// Uses the CLI's official sign-in or sign-out. The browser and session belong to the CLI.
    pub async fn claude_auth(&self, sign_in: bool) -> ClaudeStatus {
        self.programs.run(Some(sign_in)).await
    }

    /// Stops waiting for a browser sign-in that the author cancelled.
    pub fn cancel_claude_auth(&self) {
        self.programs.cancel_auth(false);
    }

    /// Reads the Codex CLI's authentication mode, or starts its ChatGPT sign-in.
    pub async fn codex_connection(&self, login: bool) -> CodexStatus {
        self.programs.run_codex(login).await
    }

    /// Which of the two assistants can answer. Each is asked only when nothing it said before still holds: a
    /// sign-in, a sign-out, a turn that fails or a look at «Conexiones» says it anew.
    pub async fn connected_assistants(&self) -> Connected {
        self.programs.connected().await
    }

    /// The same where only Codex matters, so that Claude Code is not started for it.
    pub async fn codex_connected(&self) -> bool {
        self.programs.codex_connected().await
    }

    /// Whether the assistant a request names can answer. Only Codex has to be asked: a request that names none asks nobody.
    pub async fn named_can_answer(&self, model: Option<Model>) -> bool {
        model != Some(Model::Codex) || self.codex_connected().await
    }

    /// Stops waiting for Codex's browser sign-in.
    pub fn cancel_codex_login(&self) {
        self.programs.cancel_auth(true);
    }

    /// The models Claude Code and Codex offer on this Mac, asked of each tool when first needed.
    pub async fn model_catalogue(&self) -> ModelCatalogue {
        self.programs.model_catalogue().await
    }

    /// The connection of a tool is checked again: what it offers is asked again when next needed.
    pub fn forget_model_list(&self, tool: Model) {
        self.programs.forget_models(tool);
    }
}
