//! A review owns its worker, MCP server and integrity check.

mod scope;
pub(crate) use scope::Scope;

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tokio_util::sync::CancellationToken;

use super::{Vivarium, claude};
use crate::comments::CommentRange;
use crate::engine::EngineEvent;
use crate::payload::{ReviewLens, ReviewProgress, ReviewStage};
use crate::store::ReviewIntegrity;

const DEADLINE: Duration = Duration::from_secs(900);
const AUDIT_INTERVAL: Duration = Duration::from_millis(250);

pub(crate) struct ReviewRun {
    cancel: CancellationToken,
    thread: Option<JoinHandle<()>>,
    active: Arc<AtomicBool>,
}

impl ReviewRun {
    pub(crate) fn active(&self) -> bool {
        self.active.load(Ordering::Acquire)
    }
}

impl Drop for ReviewRun {
    fn drop(&mut self) {
        self.cancel.cancel();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub(crate) struct ReviewTarget {
    pub(crate) work_id: String,
    pub(crate) branch_id: String,
    pub(crate) body_revision: String,
    pub(crate) selection: Option<Vec<CommentRange>>,
    pub(crate) lenses: Vec<ReviewLens>,
}

pub(crate) fn start(
    server: Vivarium,
    jobs: Arc<claude::Jobs>,
    events: Sender<EngineEvent>,
    target: ReviewTarget,
    audit: Arc<ReviewIntegrity>,
) -> io::Result<ReviewRun> {
    let work = target.work_id.clone();
    let scope = Arc::new(Scope::new(target));
    let cancel = scope.stop.clone();
    let active = Arc::new(AtomicBool::new(true));
    let running = active.clone();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let thread = thread::Builder::new()
        .name("vivarium-review".to_owned())
        .spawn(move || {
            let report = |stage| {
                let (lens, comments_by_lens) = scope.progress();
                let _ = events.send(EngineEvent::ReviewProgress(ReviewProgress {
                    work_id: work.clone(),
                    branch_id: scope.branch.clone(),
                    stage,
                    lens,
                    comments_by_lens,
                }));
            };
            let stage = runtime.block_on(run(server, &jobs.claude, &scope, &audit, &report));
            running.store(false, Ordering::Release);
            report(stage);
        })?;
    Ok(ReviewRun {
        cancel,
        thread: Some(thread),
        active,
    })
}

async fn run(
    server: Vivarium,
    claude: &claude::Claude,
    scope: &Arc<Scope>,
    audit: &Arc<ReviewIntegrity>,
    report: &impl Fn(ReviewStage),
) -> ReviewStage {
    if scope.stop.is_cancelled() {
        return ReviewStage::Cancelled;
    }
    if audit.check(&scope.stop).is_err() {
        return interrupted_baseline(&scope.stop);
    }
    let Some(server) = server.for_review(scope.clone()).and_then(super::start) else {
        return ReviewStage::McpUnavailable;
    };
    let prompt = scope.prompt();
    let token = server.token.clone();
    let review = claude.review(server.address, &token, &prompt, &scope.stop, |stage| {
        if stage == ReviewStage::ReadingBranch {
            scope.ready();
        }
        report(stage);
    });
    tokio::pin!(review);
    let (stage, cancelled) = tokio::select! {
        biased;
        result = monitor(audit, &server.stop, &scope.stop) => {
            scope.stop.cancel();
            review.await;
            (result, false)
        }
        stage = &mut review => (stage, scope.stop.is_cancelled()),
    };
    scope.stop.cancel();
    drop(server);
    if audit.check(&CancellationToken::new()).is_err() {
        return ReviewStage::IntegrityError;
    }
    scope.outcome(stage, cancelled)
}

fn interrupted_baseline(stop: &CancellationToken) -> ReviewStage {
    if stop.is_cancelled() {
        ReviewStage::Cancelled
    } else {
        ReviewStage::IntegrityError
    }
}

async fn monitor(
    audit: &Arc<ReviewIntegrity>,
    server: &CancellationToken,
    stop: &CancellationToken,
) -> ReviewStage {
    let check = async {
        loop {
            tokio::time::sleep(AUDIT_INTERVAL).await;
            let audit = audit.clone();
            let cancel = stop.clone();
            if !tokio::task::spawn_blocking(move || audit.check_changes(&cancel))
                .await
                .is_ok_and(|result| result.is_ok())
            {
                return interrupted_baseline(stop);
            }
        }
    };
    tokio::select! {
        stage = check => stage,
        () = server.cancelled() => ReviewStage::McpUnavailable,
        () = tokio::time::sleep(DEADLINE) => ReviewStage::Error,
    }
}
