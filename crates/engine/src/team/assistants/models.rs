//! Which model does each kind of task, and how hard it thinks: the `models` block of the agent's
//! `settings.json`, the one place Settings keeps both. It is merged key by key from the app's
//! defaults to the space's layer and the work's, and one function turns a task's route into the
//! arguments of a launch for Claude Code or for Codex. A route's model also says which of the two
//! runs the task: `claude` or `codex` alone, or a model name that belongs to one of them. A route
//! says nothing about what a run may do: every isolation flag stays where it is.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::base::assistants::Model;
use crate::team::assistants::effort::Effort;
use crate::team::assistants::tasks::{self, Task};

/// The most characters a model name may have.
const NAME_LIMIT: usize = 80;
/// The most models a route may fall back to.
const FALLBACK_LIMIT: usize = 4;

/// What a route says in a file: a model alone, or the model, the effort and the models to fall back to.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
enum RawRoute {
    Name(String),
    Detail(Detail),
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Detail {
    model: Option<String>,
    effort: Option<Effort>,
    fallback: Option<Vec<String>>,
}

impl RawRoute {
    fn detail(&self) -> Detail {
        match self {
            RawRoute::Name(model) => Detail {
                model: Some(model.clone()),
                ..Detail::default()
            },
            RawRoute::Detail(detail) => detail.clone(),
        }
    }
}

/// What the `models` block of one file holds: only the routes it changes.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct RawModels {
    chat: Option<RawRoute>,
    draft: Option<RawRoute>,
    review: Option<RawRoute>,
    scene: Option<RawRoute>,
    close: Option<RawRoute>,
    migration: Option<RawRoute>,
    presence: Option<RawRoute>,
    light: Option<RawRoute>,
}

impl RawModels {
    fn of(&self, task: Task) -> Option<&RawRoute> {
        match task {
            Task::Chat => &self.chat,
            Task::Draft => &self.draft,
            Task::Review => &self.review,
            Task::Consistency => &self.scene,
            Task::Close => &self.close,
            Task::Migration => &self.migration,
            Task::Presence => &self.presence,
            Task::Light => &self.light,
        }
        .as_ref()
    }

    /// The model this layer names for a task, if it names one.
    pub(crate) fn named(&self, task: Task) -> Option<String> {
        self.of(task)?.detail().model
    }

    /// Which of the two this layer asks to run a task, when its model names one.
    pub(crate) fn provider(&self, task: Task) -> Option<Model> {
        self.named(task).as_deref().map(provider)
    }

    /// Whether every name is a model name and no route falls back to too many.
    pub(crate) fn valid(&self) -> bool {
        Task::ALL.into_iter().all(|task| {
            let detail = self.of(task).map(RawRoute::detail).unwrap_or_default();
            detail.model.iter().all(|name| name_ok(name))
                && detail.fallback.iter().all(|names| {
                    names.len() <= FALLBACK_LIMIT && names.iter().all(|name| name_ok(name))
                })
        })
    }
}

/// A model's name, as loosely as can be told: an alias (`opus`, `sonnet`, `haiku`) or a full id
/// (`claude-opus-4-1`, `gpt-5`, `sonnet[1m]`). Claude Code and Codex are the ones that know the models.
pub(crate) fn name_ok(name: &str) -> bool {
    name.len() <= NAME_LIMIT
        && name
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphanumeric())
        && name.chars().all(|ch| {
            ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-' | ':' | '[' | ']' | '/')
        })
}

/// The words a route's model may hold to choose who runs a task and leave the model to their own
/// default: they never reach a command line as a model's name.
const CLAUDE: &str = "claude";
const CODEX: &str = "codex";

/// Which of the two runs a task whose route names this model: Claude for its word and its names,
/// Codex for its word and every other name.
pub(crate) fn provider(name: &str) -> Model {
    if name == CLAUDE || claude_name(name) {
        Model::Claude
    } else {
        Model::Codex
    }
}

/// The word a route holds to have a task run by `model` on its own default.
pub(crate) const fn word(model: Model) -> &'static str {
    match model {
        Model::Claude => CLAUDE,
        Model::Codex => CODEX,
    }
}

/// Whether a name is one to pass on as a model's, not one of the two words that only choose who runs.
fn names_a_model(name: &str) -> bool {
    name != CLAUDE && name != CODEX
}

/// Whether a name is one of Claude's: the aliases Claude Code knows or an Anthropic id.
fn claude_name(name: &str) -> bool {
    let base = name.split('[').next().unwrap_or(name).to_ascii_lowercase();
    matches!(
        base.as_str(),
        "opus" | "sonnet" | "haiku" | "fable" | "opusplan" | "best" | "default"
    ) || base.starts_with("claude-")
        || base.contains("anthropic.")
}

/// The model, the effort and the models to fall back to for one kind of task.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelRoute {
    /// None: the model Claude Code or Codex would use on their own.
    pub model: Option<String>,
    /// None: the effort they would use on their own.
    pub effort: Option<Effort>,
    pub fallback: Vec<String>,
}

impl ModelRoute {
    fn light() -> Self {
        Self {
            model: Some("haiku".to_owned()),
            effort: Some(Effort::Low),
            fallback: vec!["sonnet".to_owned()],
        }
    }

    fn over(mut self, layer: Option<&RawRoute>) -> Self {
        let Some(layer) = layer else {
            return self;
        };
        let set = layer.detail();
        if set.model.is_some() {
            self.model = set.model;
        }
        if set.effort.is_some() {
            self.effort = set.effort;
        }
        if let Some(fallback) = set.fallback {
            self.fallback = fallback;
        }
        self
    }

    /// The model of the route that reaches `tool`: a name of the other one never does.
    pub(crate) fn model_of(&self, tool: Model) -> Option<&str> {
        self.model.as_deref().filter(|name| match tool {
            Model::Claude => claude_name(name),
            Model::Codex => !claude_name(name) && names_a_model(name),
        })
    }

    fn effort_of(&self, tool: Model, admitted: Option<&[Effort]>) -> Option<Effort> {
        self.effort.and_then(|effort| effort.fitted(tool, admitted))
    }

    /// Claude Code's flags: the model, the effort and the models to fall back to. A name that is not
    /// Claude's is Codex's and never reaches Claude Code.
    fn claude_arguments(&self, admitted: Option<&[Effort]>) -> Vec<String> {
        let model = self.model_of(Model::Claude);
        let fallback: Vec<&str> = self
            .fallback
            .iter()
            .map(String::as_str)
            .filter(|name| claude_name(name) && Some(*name) != model)
            .collect();
        let mut arguments = Vec::new();
        if let Some(model) = model {
            arguments.extend(["--model".to_owned(), model.to_owned()]);
        }
        if !fallback.is_empty() {
            arguments.extend(["--fallback-model".to_owned(), fallback.join(",")]);
        }
        if let Some(effort) = self.effort_of(Model::Claude, admitted) {
            arguments.extend(["--effort".to_owned(), effort.word().to_owned()]);
        }
        arguments
    }

    /// Codex's flags: the model and the reasoning effort. Codex has no fallback, and a name that is
    /// Claude's never reaches it.
    fn codex_arguments(&self, admitted: Option<&[Effort]>) -> Vec<String> {
        let mut arguments = Vec::new();
        if let Some(model) = self.model_of(Model::Codex) {
            arguments.extend(["-m".to_owned(), model.to_owned()]);
        }
        if let Some(effort) = self.effort_of(Model::Codex, admitted) {
            arguments.extend([
                "-c".to_owned(),
                format!(r#"model_reasoning_effort="{}""#, effort.word()),
            ]);
        }
        arguments
    }
}

/// The route of every kind of task.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Routing([ModelRoute; 8]);

impl Default for Routing {
    /// The tasks that need her model's judgment run on it, as they always did; the light ones (the
    /// presence check and the background passes) run on the fast model, at low effort, with the next
    /// one up to fall back to.
    fn default() -> Self {
        Self(Task::ALL.map(|task| match task {
            Task::Presence | Task::Light => ModelRoute::light(),
            Task::Chat
            | Task::Draft
            | Task::Review
            | Task::Consistency
            | Task::Close
            | Task::Migration => ModelRoute::default(),
        }))
    }
}

impl Routing {
    /// These routes with the ones a layer sets laid over them, key by key.
    pub(crate) fn over(self, layer: &RawModels) -> Self {
        Self(Task::ALL.map(|task| self.0[task.index()].clone().over(layer.of(task))))
    }

    /// These routes with `name` as the model of a task, when there is one: a conversation's own choice.
    pub(crate) fn naming(mut self, task: Task, name: Option<&str>) -> Self {
        if let Some(name) = name {
            self.0[task.index()].model = Some(name.to_owned());
        }
        self
    }

    pub(crate) fn route(&self, task: Task) -> &ModelRoute {
        &self.0[task.index()]
    }

    /// The flags that go to `model` for a task of this task. Every task asks for its tuning here and
    /// nowhere else.
    pub(crate) fn arguments(
        &self,
        task: Task,
        model: Model,
        admitted: Option<&[Effort]>,
    ) -> Vec<String> {
        let route = self.route(task);
        match model {
            Model::Claude => route.claude_arguments(admitted),
            Model::Codex => route.codex_arguments(admitted),
        }
    }
}

/// One task as Settings shows it: what the space sets, what holds when it sets nothing, and who may
/// run it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TaskRoute {
    pub task: Task,
    /// What the space's own file says.
    pub chosen: ModelRoute,
    /// What holds for a key the file does not set.
    pub default: ModelRoute,
    /// Who runs the task when the file names no model for it, with the connections of now.
    pub by_default: Model,
    /// Who the author can choose to run it now: Claude, and Codex while it is connected.
    pub offers: Vec<Model>,
    /// Whether the file asks for Codex while it is not connected: the runs go to Claude, and Settings
    /// shows Claude, until Codex is back.
    pub away: bool,
}

/// What a task's route is in the space's layer alone, laid over the defaults, with who runs each
/// while Codex is or is not connected.
pub(crate) fn task_routes(space: &RawModels, codex_connected: bool) -> Vec<TaskRoute> {
    let defaults = Routing::default();
    let chosen = Routing::default().over(space);
    Task::ALL
        .into_iter()
        .map(|task| TaskRoute {
            task,
            chosen: chosen.route(task).clone(),
            default: defaults.route(task).clone(),
            by_default: tasks::resolve(None, task, codex_connected),
            offers: [Some(Model::Claude), codex_connected.then_some(Model::Codex)]
                .into_iter()
                .flatten()
                .collect(),
            away: space.provider(task) == Some(Model::Codex) && !codex_connected,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn models(text: &str) -> RawModels {
        serde_json::from_str(text).unwrap_or_default()
    }

    fn launch(routing: &Routing, task: Task, model: Model) -> Vec<String> {
        routing.arguments(task, model, None)
    }

    #[test]
    fn the_judging_tasks_ask_for_nothing_and_the_light_ones_for_haiku_at_low_effort() {
        let routing = Routing::default();
        for task in [Task::Chat, Task::Review, Task::Consistency, Task::Close] {
            assert!(launch(&routing, task, Model::Claude).is_empty(), "{task:?}");
            assert!(launch(&routing, task, Model::Codex).is_empty(), "{task:?}");
        }
        for task in [Task::Presence, Task::Light] {
            assert_eq!(
                launch(&routing, task, Model::Claude),
                [
                    "--model",
                    "haiku",
                    "--fallback-model",
                    "sonnet",
                    "--effort",
                    "low"
                ],
                "{task:?}"
            );
            assert_eq!(
                launch(&routing, task, Model::Codex),
                ["-c", r#"model_reasoning_effort="low""#],
                "{task:?}"
            );
        }
    }

    #[test]
    fn a_layer_sets_a_route_whole_or_one_key_at_a_time() {
        let space = models(r#"{"chat":"opus","presence":{"effort":"medium"}}"#);
        let work = models(r#"{"chat":{"effort":"high","fallback":["sonnet","haiku"]}}"#);
        let routing = Routing::default().over(&space).over(&work);
        assert_eq!(
            launch(&routing, Task::Chat, Model::Claude),
            [
                "--model",
                "opus",
                "--fallback-model",
                "sonnet,haiku",
                "--effort",
                "high"
            ]
        );
        // Only the effort changed: the model and the fallback of the default stay.
        assert_eq!(
            launch(&routing, Task::Presence, Model::Claude),
            [
                "--model",
                "haiku",
                "--fallback-model",
                "sonnet",
                "--effort",
                "medium"
            ]
        );
    }

    #[test]
    fn codex_takes_its_own_model_and_the_effort_and_claude_never_sees_it() {
        let routing = Routing::default().over(&models(
            r#"{"review":{"model":"gpt-5","effort":"high","fallback":["sonnet"]}}"#,
        ));
        assert_eq!(
            launch(&routing, Task::Review, Model::Codex),
            ["-m", "gpt-5", "-c", r#"model_reasoning_effort="high""#]
        );
        assert_eq!(
            launch(&routing, Task::Review, Model::Claude),
            ["--fallback-model", "sonnet", "--effort", "high"]
        );
        let aliased = Routing::default().over(&models(r#"{"chat":"claude-opus-4-1"}"#));
        assert!(launch(&aliased, Task::Chat, Model::Codex).is_empty());
    }

    #[test]
    fn a_fallback_that_is_the_model_itself_is_dropped() {
        let routing = Routing::default().over(&models(
            r#"{"chat":{"model":"sonnet","fallback":["sonnet","haiku"]}}"#,
        ));
        assert_eq!(
            launch(&routing, Task::Chat, Model::Claude),
            ["--model", "sonnet", "--fallback-model", "haiku"]
        );
    }

    #[test]
    fn names_are_checked_loosely_and_nothing_with_a_space_or_a_flag_passes() {
        for good in [
            "opus",
            "claude-opus-4-1",
            "sonnet[1m]",
            "gpt-5.1-codex",
            "o3",
        ] {
            assert!(name_ok(good), "{good}");
        }
        for bad in [
            "",
            "--model",
            "-opus",
            "two words",
            "a;b",
            "$(x)",
            &"x".repeat(81),
        ] {
            assert!(!name_ok(bad), "{bad}");
        }
        assert!(models(r#"{"chat":"opus"}"#).valid());
        assert!(!models(r#"{"chat":"two words"}"#).valid());
        assert!(!models(r#"{"chat":{"fallback":["a","b","c","d","e"]}}"#).valid());
    }

    #[test]
    fn the_settings_view_tells_what_the_space_chose_and_what_holds_without_it() {
        let rows = task_routes(
            &models(r#"{"close":{"model":"opus","effort":"high"}}"#),
            false,
        );
        let close = rows.iter().find(|row| row.task == Task::Close);
        assert_eq!(
            close.map(|row| row.chosen.model.as_deref()),
            Some(Some("opus"))
        );
        assert_eq!(close.map(|row| row.default.model.as_deref()), Some(None));
        assert_eq!(rows.len(), 8);
        let tasks: Vec<Task> = rows.iter().map(|row| row.task).collect();
        assert_eq!(tasks, Task::ALL);
    }

    #[test]
    fn the_two_words_choose_who_runs_a_task_and_never_reach_a_command_line() {
        assert_eq!(provider("claude"), Model::Claude);
        assert_eq!(provider("opus"), Model::Claude);
        assert_eq!(provider("claude-opus-4-1"), Model::Claude);
        assert_eq!(provider("codex"), Model::Codex);
        assert_eq!(provider("gpt-5"), Model::Codex);
        let routing = Routing::default().over(&models(
            r#"{"chat":"claude","scene":{"model":"codex","effort":"high"}}"#,
        ));
        assert!(launch(&routing, Task::Chat, Model::Claude).is_empty());
        assert!(launch(&routing, Task::Chat, Model::Codex).is_empty());
        assert_eq!(
            launch(&routing, Task::Consistency, Model::Codex),
            ["-c", r#"model_reasoning_effort="high""#]
        );
        assert_eq!(
            launch(&routing, Task::Consistency, Model::Claude),
            ["--effort", "high"]
        );
    }

    #[test]
    fn a_draft_and_a_migration_have_routes_of_their_own() {
        let routing = Routing::default().over(&models(
            r#"{"chat":"opus","draft":{"model":"sonnet","effort":"high"},"migration":{"effort":"low"}}"#,
        ));
        assert_eq!(
            launch(&routing, Task::Draft, Model::Claude),
            ["--model", "sonnet", "--effort", "high"]
        );
        assert_eq!(
            launch(&routing, Task::Migration, Model::Claude),
            ["--effort", "low"]
        );
        assert_eq!(
            launch(&routing, Task::Chat, Model::Claude),
            ["--model", "opus"]
        );
        let space = models(r#"{"draft":"codex","close":"gpt-5"}"#);
        assert_eq!(space.provider(Task::Draft), Some(Model::Codex));
        assert_eq!(space.provider(Task::Close), Some(Model::Codex));
        assert_eq!(space.provider(Task::Chat), None);
    }

    #[test]
    fn a_conversations_model_takes_the_place_of_the_routes_and_reaches_its_tool() {
        let routing = Routing::default().over(&models(
            r#"{"chat":{"model":"opus","effort":"high","fallback":["sonnet"]}}"#,
        ));
        let earlier = routing.clone().naming(Task::Chat, Some("claude-opus-5-5"));
        assert_eq!(
            launch(&earlier, Task::Chat, Model::Claude),
            [
                "--model",
                "claude-opus-5-5",
                "--fallback-model",
                "sonnet",
                "--effort",
                "high"
            ]
        );
        let codex = routing.clone().naming(Task::Chat, Some("gpt-6-sol"));
        assert_eq!(
            launch(&codex, Task::Chat, Model::Codex)[..2],
            ["-m", "gpt-6-sol"]
        );
        // The tool's own choice: no model is named, whatever the route says.
        let own = routing.clone().naming(Task::Chat, Some("claude"));
        assert!(!launch(&own, Task::Chat, Model::Claude).contains(&"--model".to_owned()));
        assert_eq!(routing.clone().naming(Task::Chat, None), routing);
    }

    #[test]
    fn the_effort_is_fitted_to_the_tool_and_the_model_that_really_run() {
        let routing = Routing::default().over(&models(
            r#"{"chat":{"model":"codex","effort":"ultra"},"close":{"model":"claude-opus-4-6","effort":"xhigh"}}"#,
        ));
        // A conversation moved to Claude answers a task that was on Codex.
        let moved = routing.clone().naming(Task::Chat, Some("claude"));
        assert_eq!(
            launch(&moved, Task::Chat, Model::Claude),
            ["--effort", "max"]
        );
        assert_eq!(
            launch(&routing, Task::Chat, Model::Codex),
            ["-c", r#"model_reasoning_effort="xhigh""#]
        );
        let opus = [Effort::Low, Effort::Medium, Effort::High, Effort::Max];
        let known = routing.arguments(Task::Close, Model::Claude, Some(&opus));
        assert_eq!(known, ["--model", "claude-opus-4-6", "--effort", "high"]);
        let none = routing.arguments(Task::Close, Model::Claude, Some(&[]));
        assert_eq!(none, ["--model", "claude-opus-4-6"]);
    }

    #[test]
    fn codex_is_offered_for_every_task_while_it_is_connected() {
        let offers = |rows: &[TaskRoute], task: Task| {
            rows.iter()
                .find(|row| row.task == task)
                .map(|row| (row.offers.clone(), row.by_default))
        };
        let connected = task_routes(&RawModels::default(), true);
        assert_eq!(
            offers(&connected, Task::Consistency),
            Some((vec![Model::Claude, Model::Codex], Model::Codex)),
            "the consistency goes to Codex when it is there"
        );
        assert_eq!(
            offers(&connected, Task::Chat),
            Some((vec![Model::Claude, Model::Codex], Model::Claude))
        );
        for task in [Task::Close, Task::Migration] {
            assert_eq!(
                offers(&connected, task),
                Some((vec![Model::Claude, Model::Codex], Model::Claude)),
                "it can be Codex's, and is Claude's until the author says so"
            );
        }
        let alone = task_routes(&models(r#"{"review":"codex","close":"gpt-5"}"#), false);
        assert_eq!(
            offers(&alone, Task::Review),
            Some((vec![Model::Claude], Model::Claude)),
            "no Codex while it is away"
        );
        assert_eq!(
            offers(&alone, Task::Consistency),
            Some((vec![Model::Claude], Model::Claude))
        );
        let away: Vec<Task> = alone
            .iter()
            .filter(|row| row.away)
            .map(|row| row.task)
            .collect();
        assert_eq!(away, [Task::Review, Task::Close], "its runs go to Claude");
        let back = task_routes(&models(r#"{"review":"codex"}"#), true);
        assert!(back.iter().all(|row| !row.away));
        for task in Task::ALL {
            assert_eq!(Task::ALL[task.index()], task);
        }
    }
}
