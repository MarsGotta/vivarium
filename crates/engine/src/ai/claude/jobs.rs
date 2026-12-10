//! Tracks connection jobs so quitting can cancel and drain them on the blocking thread.

use std::sync::{Arc, Condvar, Mutex};

use tokio_util::sync::CancellationToken;

use super::Claude;
use crate::engine::lock;
use crate::payload::ClaudeStatus;

#[derive(Default)]
pub(crate) struct Jobs {
    stop: CancellationToken,
    state: Mutex<Active>,
    drained: Condvar,
    pub(crate) claude: Claude,
}

#[derive(Default)]
struct Active {
    count: usize,
    auth: Option<CancellationToken>,
}

struct Job {
    jobs: Arc<Jobs>,
    auth: bool,
    cancel: CancellationToken,
}

impl Jobs {
    pub(crate) async fn run(self: &Arc<Self>, auth: Option<bool>) -> ClaudeStatus {
        let Some(job) = self.register(auth.is_some()) else {
            return ClaudeStatus::Error;
        };
        // A dropped IPC request must not drop a running child before it is reaped.
        tokio::spawn(async move {
            match auth {
                Some(sign_in) => job.jobs.claude.auth(sign_in, &job.cancel).await,
                None => job.jobs.claude.status(&job.cancel).await,
            }
        })
        .await
        .unwrap_or(ClaudeStatus::Error)
    }

    fn register(self: &Arc<Self>, auth: bool) -> Option<Job> {
        let mut active = lock(&self.state);
        if self.stop.is_cancelled() || (auth && active.auth.is_some()) {
            return None;
        }
        let cancel = self.stop.child_token();
        if auth {
            active.auth = Some(cancel.clone());
        }
        active.count += 1;
        Some(Job {
            jobs: self.clone(),
            auth,
            cancel,
        })
    }

    pub(crate) fn cancel_auth(&self) {
        if let Some(cancel) = &lock(&self.state).auth {
            cancel.cancel();
        }
    }

    pub(crate) fn stopping(&self) -> bool {
        self.stop.is_cancelled()
    }

    pub(crate) fn stop(&self) {
        self.stop.cancel();
    }

    pub(crate) fn wait(&self) {
        drop(
            self.drained
                .wait_while(lock(&self.state), |active| active.count > 0),
        );
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        let mut active = lock(&self.jobs.state);
        if self.auth {
            active.auth = None;
        }
        active.count -= 1;
        self.jobs.drained.notify_all();
    }
}
