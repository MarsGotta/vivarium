//! An editorial run that looks at the places still telling a version the author replaced and proposes,
//! for each one, the change that tells the new version. It reads the work and queues proposals; the
//! author decides each one, and nothing is written until they do.

use std::io;
use std::sync::{Arc, atomic::Ordering, mpsc::Sender};

use tokio_util::sync::CancellationToken;

use super::close::{Completion, PlanWriter, VoiceReader, VoiceWriter, Writer};
use super::{Vivarium, claude, close, review};
use crate::settings::Task;
use crate::{payload::ReviewStage, store};

/// What a propagation needs: the decision, the places to look at and how to keep what is proposed.
pub(crate) struct Run {
    /// The decision's root id.
    pub(crate) decision: String,
    /// The branches the run may read besides the decision.
    pub(crate) readable: Vec<String>,
    /// The prompt: the decision, its phrases and each place with its sentences.
    pub(crate) prompt: String,
    pub(crate) write: Writer,
    pub(crate) voice: VoiceWriter,
    pub(crate) read_voice: VoiceReader,
    pub(crate) complete: Completion,
    pub(crate) audit: Arc<store::ReviewIntegrity>,
    pub(crate) result: Sender<ReviewStage>,
}

pub(crate) fn start(
    vivarium: Vivarium,
    agent: claude::Agent,
    Run {
        decision,
        readable,
        prompt,
        write,
        voice,
        read_voice,
        complete,
        audit,
        result,
    }: Run,
) -> io::Result<review::AgentRun> {
    let stop = CancellationToken::new();
    let scope = Arc::new(close::Scope {
        branch: decision,
        stop: stop.clone(),
        write,
        voice,
        read_voice,
        plan: None::<(String, PlanWriter)>,
        practice: None,
        decision: Box::new(|_, _| {
            Err(crate::error::EngineError::Invalid(
                "a propagation records no decision".to_owned(),
            ))
        }),
        function: Box::new(|_, _| {
            Err(crate::error::EngineError::Invalid(
                "a propagation records no character function".to_owned(),
            ))
        }),
        readable,
    });
    let tuning = agent.tuning(Task::Close);
    review::spawn("vivarium-propagate", stop, move |running, runtime| {
        let mut stage = match agent.claude() {
            Some(claude) => {
                runtime.block_on(run(vivarium, (claude, &tuning), &scope, &prompt, &audit))
            }
            None => ReviewStage::Error,
        };
        if stage == ReviewStage::Done && complete().is_err() {
            stage = ReviewStage::Error;
        }
        running.store(false, Ordering::Release);
        let _ = result.send(stage);
    })
}

async fn run(
    vivarium: Vivarium,
    claude: review::Tuned<'_>,
    scope: &Arc<close::Scope>,
    prompt: &str,
    audit: &Arc<store::ReviewIntegrity>,
) -> ReviewStage {
    if audit.check(&scope.stop).is_err() {
        return ReviewStage::IntegrityError;
    }
    let Some(server) = vivarium
        .for_propagation(scope.clone())
        .and_then(super::start)
    else {
        return ReviewStage::McpUnavailable;
    };
    review::audited_run(
        server,
        claude,
        None,
        prompt,
        &scope.stop,
        audit,
        &|_| {},
        true,
    )
    .await
}
