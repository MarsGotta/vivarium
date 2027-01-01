//! Claude Code and Codex, the programs of this Mac: what both need to be run, how each is, which of the
//! two does a task, and with which model and effort.

mod ask;
mod catalogue;
mod choice;
mod claude;
mod codex;
mod effort;
mod known;
mod limits;
mod model_choice;
mod models;
mod one_turn;
mod process;
mod programs;
mod pulse;
mod ran;
mod record;
mod reply;
mod tasks;
#[cfg(all(debug_assertions, feature = "e2e-webdriver"))]
mod test_assistant;

pub(crate) use ask::{Follows, Reply, State, Turn};
pub use catalogue::{ListedModel, ModelCatalogue};
pub(crate) use choice::{Assistant, Note};
#[cfg(test)]
pub(crate) use claude::review_command;
pub(crate) use claude::{ResetAt, clear_stale};
#[cfg(test)]
pub(crate) use codex::vivarium_server;
pub use effort::Effort;
pub(crate) use model_choice::{choose as choose_model, routing, space_models, space_routes};
pub use models::{ModelRoute, TaskRoute};
pub(crate) use models::{RawModels, name_ok, provider as model_provider, word};
pub(crate) use one_turn::OneTurn;
pub(crate) use process::clear_run_folders;
pub(crate) use programs::Programs;
pub(crate) use ran::Ran;
pub(crate) use record::{cut_off, refused, timed};
pub(crate) use reply::ChatOutput;
pub use tasks::{ModelSettings, Task, TaskModel};
pub(crate) use tasks::{adopt_old_models, model_in, models_in};
#[cfg(all(debug_assertions, feature = "e2e-webdriver"))]
pub(crate) use test_assistant::launch;

/// The variable that carries the token of the run's tools to the program.
pub(crate) const TOKEN: &str = "VIVARIUM_MCP_TOKEN";
