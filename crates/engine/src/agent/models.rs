//! Which model does each kind of task, and how hard it thinks: the `models` block of the agent's
//! `settings.json`, the one place Settings keeps both. It is merged key by key from the app's
//! defaults to the space's layer and the work's, and one function turns a task's route into the
//! arguments of a launch for Claude Code or for Codex. A route's model also says which of the two
//! runs the task: `claude` or `codex` alone, or a model name that belongs to one of them. A route
//! says nothing about what a run may do: every isolation flag stays where it is.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::settings::{Model, Task};

/// The most characters a model name may have.
const NAME_LIMIT: usize = 80;
/// The most models a route may fall back to.
const FALLBACK_LIMIT: usize = 4;

/// A kind of task, for the model it asks for.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Duty {
    /// The conversation and the work that needs her model's full judgment.
    Chat,
    /// A draft the author asks for.
    Draft,
    /// The review lenses and the replies to a comment.
    Review,
    /// The checks that read scenes: consistency.
    Scene,
    /// The close of a part.
    Close,
    /// Bringing a folder in and sharing out the lines of the canon.
    Migration,
    /// The fast check of who is present in a scene.
    Presence,
    /// The background passes: the audit and the preferences proposed.
    Light,
}

impl Duty {
    /// Every duty, in the order Settings draws them.
    pub(crate) const ALL: [Duty; 8] = [
        Duty::Chat,
        Duty::Draft,
        Duty::Review,
        Duty::Scene,
        Duty::Close,
        Duty::Migration,
        Duty::Presence,
        Duty::Light,
    ];

    /// The task whose runs this duty tunes: the same work under the name the runs use.
    #[must_use]
    pub const fn task(self) -> Task {
        match self {
            Duty::Chat => Task::Chat,
            Duty::Draft => Task::Draft,
            Duty::Review => Task::Review,
            Duty::Scene => Task::Consistency,
            Duty::Close => Task::Close,
            Duty::Migration => Task::Migration,
            Duty::Presence => Task::Presence,
            Duty::Light => Task::Light,
        }
    }

    /// The duty that tunes the runs of a task.
    #[must_use]
    pub const fn of(task: Task) -> Self {
        match task {
            Task::Chat => Duty::Chat,
            Task::Draft => Duty::Draft,
            Task::Review => Duty::Review,
            Task::Consistency => Duty::Scene,
            Task::Close => Duty::Close,
            Task::Migration => Duty::Migration,
            Task::Presence => Duty::Presence,
            Task::Light => Duty::Light,
        }
    }

    fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|duty| *duty == self)
            .unwrap_or_default()
    }

    /// The key of the duty in the file.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Duty::Chat => "chat",
            Duty::Draft => "draft",
            Duty::Review => "review",
            Duty::Scene => "scene",
            Duty::Close => "close",
            Duty::Migration => "migration",
            Duty::Presence => "presence",
            Duty::Light => "light",
        }
    }
}

/// How much a model thinks before it answers.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    Low,
    Medium,
    High,
}

impl Effort {
    fn word(self) -> &'static str {
        match self {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
        }
    }
}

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
    fn of(&self, duty: Duty) -> Option<&RawRoute> {
        match duty {
            Duty::Chat => &self.chat,
            Duty::Draft => &self.draft,
            Duty::Review => &self.review,
            Duty::Scene => &self.scene,
            Duty::Close => &self.close,
            Duty::Migration => &self.migration,
            Duty::Presence => &self.presence,
            Duty::Light => &self.light,
        }
        .as_ref()
    }

    /// The model this layer names for a duty, if it names one.
    pub(crate) fn named(&self, duty: Duty) -> Option<String> {
        self.of(duty)?.detail().model
    }

    /// Which of the two this layer asks to run a duty, when its model names one.
    pub(crate) fn provider(&self, duty: Duty) -> Option<Model> {
        self.named(duty).as_deref().map(provider)
    }

    /// Whether every name is a model name and no route falls back to too many.
    pub(crate) fn valid(&self) -> bool {
        Duty::ALL.into_iter().all(|duty| {
            let detail = self.of(duty).map(RawRoute::detail).unwrap_or_default();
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

    /// Claude Code's flags: the model, the effort and the models to fall back to. A name that is not
    /// Claude's is Codex's and never reaches Claude Code.
    fn claude_arguments(&self) -> Vec<String> {
        let model = self.model.as_deref().filter(|name| claude_name(name));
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
        if let Some(effort) = self.effort {
            arguments.extend(["--effort".to_owned(), effort.word().to_owned()]);
        }
        arguments
    }

    /// Codex's flags: the model and the reasoning effort. Codex has no fallback, and a name that is
    /// Claude's never reaches it.
    fn codex_arguments(&self) -> Vec<String> {
        let mut arguments = Vec::new();
        if let Some(model) = self
            .model
            .as_deref()
            .filter(|name| !claude_name(name) && names_a_model(name))
        {
            arguments.extend(["-m".to_owned(), model.to_owned()]);
        }
        if let Some(effort) = self.effort {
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
        Self(Duty::ALL.map(|duty| match duty {
            Duty::Presence | Duty::Light => ModelRoute::light(),
            Duty::Chat
            | Duty::Draft
            | Duty::Review
            | Duty::Scene
            | Duty::Close
            | Duty::Migration => ModelRoute::default(),
        }))
    }
}

impl Routing {
    /// These routes with the ones a layer sets laid over them, key by key.
    pub(crate) fn over(self, layer: &RawModels) -> Self {
        Self(Duty::ALL.map(|duty| self.0[duty.index()].clone().over(layer.of(duty))))
    }

    pub(crate) fn route(&self, duty: Duty) -> &ModelRoute {
        &self.0[duty.index()]
    }

    /// The flags that go to `model` for a task of this duty. Every task asks for its tuning here and
    /// nowhere else.
    pub(crate) fn arguments(&self, duty: Duty, model: Model) -> Vec<String> {
        let route = self.route(duty);
        match model {
            Model::Claude => route.claude_arguments(),
            Model::Codex => route.codex_arguments(),
        }
    }
}

/// One duty as Settings shows it: what the space sets, what holds when it sets nothing, and who may
/// run it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DutyRoute {
    pub duty: Duty,
    /// What the space's own file says.
    pub chosen: ModelRoute,
    /// What holds for a key the file does not set.
    pub default: ModelRoute,
    /// Who runs the duty when the file names no model for it, with the connections of now.
    pub by_default: Model,
    /// Who the author can choose to run it now: Claude, and Codex where it can do the duty and is
    /// connected.
    pub offers: Vec<Model>,
    /// Whether the file asks for Codex where Codex cannot run the duty now: the runs go to Claude, and
    /// Settings shows Claude, until Codex is back.
    pub away: bool,
}

/// What a duty's route is in the space's layer alone, laid over the defaults, with who runs each
/// while Codex is or is not connected.
pub(crate) fn duty_routes(space: &RawModels, codex_connected: bool) -> Vec<DutyRoute> {
    let defaults = Routing::default();
    let chosen = Routing::default().over(space);
    Duty::ALL
        .into_iter()
        .map(|duty| {
            let task = duty.task();
            let codex = task.runs_on_codex() && codex_connected;
            DutyRoute {
                duty,
                chosen: chosen.route(duty).clone(),
                default: defaults.route(duty).clone(),
                by_default: crate::settings::resolve(None, task, codex_connected),
                offers: [Some(Model::Claude), codex.then_some(Model::Codex)]
                    .into_iter()
                    .flatten()
                    .collect(),
                away: space.provider(duty) == Some(Model::Codex) && !codex,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn models(text: &str) -> RawModels {
        serde_json::from_str(text).unwrap_or_default()
    }

    fn launch(routing: &Routing, duty: Duty, model: Model) -> Vec<String> {
        routing.arguments(duty, model)
    }

    #[test]
    fn the_judging_tasks_ask_for_nothing_and_the_light_ones_for_haiku_at_low_effort() {
        let routing = Routing::default();
        for duty in [Duty::Chat, Duty::Review, Duty::Scene, Duty::Close] {
            assert!(launch(&routing, duty, Model::Claude).is_empty(), "{duty:?}");
            assert!(launch(&routing, duty, Model::Codex).is_empty(), "{duty:?}");
        }
        for duty in [Duty::Presence, Duty::Light] {
            assert_eq!(
                launch(&routing, duty, Model::Claude),
                [
                    "--model",
                    "haiku",
                    "--fallback-model",
                    "sonnet",
                    "--effort",
                    "low"
                ],
                "{duty:?}"
            );
            assert_eq!(
                launch(&routing, duty, Model::Codex),
                ["-c", r#"model_reasoning_effort="low""#],
                "{duty:?}"
            );
        }
    }

    #[test]
    fn a_layer_sets_a_route_whole_or_one_key_at_a_time() {
        let space = models(r#"{"chat":"opus","presence":{"effort":"medium"}}"#);
        let work = models(r#"{"chat":{"effort":"high","fallback":["sonnet","haiku"]}}"#);
        let routing = Routing::default().over(&space).over(&work);
        assert_eq!(
            launch(&routing, Duty::Chat, Model::Claude),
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
            launch(&routing, Duty::Presence, Model::Claude),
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
            launch(&routing, Duty::Review, Model::Codex),
            ["-m", "gpt-5", "-c", r#"model_reasoning_effort="high""#]
        );
        assert_eq!(
            launch(&routing, Duty::Review, Model::Claude),
            ["--fallback-model", "sonnet", "--effort", "high"]
        );
        let aliased = Routing::default().over(&models(r#"{"chat":"claude-opus-4-1"}"#));
        assert!(launch(&aliased, Duty::Chat, Model::Codex).is_empty());
    }

    #[test]
    fn a_fallback_that_is_the_model_itself_is_dropped() {
        let routing = Routing::default().over(&models(
            r#"{"chat":{"model":"sonnet","fallback":["sonnet","haiku"]}}"#,
        ));
        assert_eq!(
            launch(&routing, Duty::Chat, Model::Claude),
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
        let rows = duty_routes(
            &models(r#"{"close":{"model":"opus","effort":"high"}}"#),
            false,
        );
        let close = rows.iter().find(|row| row.duty == Duty::Close);
        assert_eq!(
            close.map(|row| row.chosen.model.as_deref()),
            Some(Some("opus"))
        );
        assert_eq!(close.map(|row| row.default.model.as_deref()), Some(None));
        assert_eq!(rows.len(), 8);
        let duties: Vec<Duty> = rows.iter().map(|row| row.duty).collect();
        assert_eq!(duties, Duty::ALL);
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
        assert!(launch(&routing, Duty::Chat, Model::Claude).is_empty());
        assert!(launch(&routing, Duty::Chat, Model::Codex).is_empty());
        assert_eq!(
            launch(&routing, Duty::Scene, Model::Codex),
            ["-c", r#"model_reasoning_effort="high""#]
        );
        assert_eq!(
            launch(&routing, Duty::Scene, Model::Claude),
            ["--effort", "high"]
        );
    }

    #[test]
    fn a_draft_and_a_migration_have_routes_of_their_own() {
        let routing = Routing::default().over(&models(
            r#"{"chat":"opus","draft":{"model":"sonnet","effort":"high"},"migration":{"effort":"low"}}"#,
        ));
        assert_eq!(
            launch(&routing, Duty::Draft, Model::Claude),
            ["--model", "sonnet", "--effort", "high"]
        );
        assert_eq!(
            launch(&routing, Duty::Migration, Model::Claude),
            ["--effort", "low"]
        );
        assert_eq!(
            launch(&routing, Duty::Chat, Model::Claude),
            ["--model", "opus"]
        );
        let space = models(r#"{"draft":"codex","close":"gpt-5"}"#);
        assert_eq!(space.provider(Duty::Draft), Some(Model::Codex));
        assert_eq!(space.provider(Duty::Close), Some(Model::Codex));
        assert_eq!(space.provider(Duty::Chat), None);
    }

    #[test]
    fn codex_is_offered_where_it_can_run_and_is_connected_or_already_chosen() {
        let offers = |rows: &[DutyRoute], duty: Duty| {
            rows.iter()
                .find(|row| row.duty == duty)
                .map(|row| (row.offers.clone(), row.by_default))
        };
        let connected = duty_routes(&RawModels::default(), true);
        assert_eq!(
            offers(&connected, Duty::Scene),
            Some((vec![Model::Claude, Model::Codex], Model::Codex)),
            "the consistency goes to Codex when it is there"
        );
        assert_eq!(
            offers(&connected, Duty::Chat),
            Some((vec![Model::Claude, Model::Codex], Model::Claude))
        );
        assert_eq!(
            offers(&connected, Duty::Close),
            Some((vec![Model::Claude], Model::Claude)),
            "the close is Claude's"
        );
        let alone = duty_routes(&models(r#"{"review":"codex","close":"gpt-5"}"#), false);
        assert_eq!(
            offers(&alone, Duty::Review),
            Some((vec![Model::Claude], Model::Claude)),
            "no Codex while it is away"
        );
        assert_eq!(
            offers(&alone, Duty::Scene),
            Some((vec![Model::Claude], Model::Claude))
        );
        let away: Vec<Duty> = alone
            .iter()
            .filter(|row| row.away)
            .map(|row| row.duty)
            .collect();
        assert_eq!(away, [Duty::Review, Duty::Close], "its runs go to Claude");
        let back = duty_routes(&models(r#"{"review":"codex"}"#), true);
        assert!(back.iter().all(|row| !row.away));
        for duty in Duty::ALL {
            assert_eq!(Duty::of(duty.task()), duty);
        }
    }
}
