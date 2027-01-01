//! The thread of a run, whichever it is, and the watch kept over the files of the work while its program answers.

use std::future::Future;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tokio_util::sync::CancellationToken;

use crate::base::locks;
use crate::store::ReviewIntegrity;
use crate::team::assistants;
use crate::team::payload::ReviewStage;

/// The longest a run lasts, whatever it says it is doing. A silent one ends sooner, where it is read.
const LONGEST: Duration = Duration::from_secs(3600);

/// Rings each time an editorial run's thread ends, for what waits until no run is active.
static ENDED: (Mutex<u64>, Condvar) = (Mutex::new(0), Condvar::new());

/// Waits until a run ends, or `at_most` passes: whoever waits checks again either way.
pub(crate) fn wait_for_a_run_to_end(at_most: Duration) {
    let ended = locks::lock(&ENDED.0);
    drop(ENDED.1.wait_timeout(ended, at_most));
}

fn ring() {
    *locks::lock(&ENDED.0) += 1;
    ENDED.1.notify_all();
}

/// How often the files are looked at while a run is at work.
const AUDIT_INTERVAL: Duration = Duration::from_millis(250);

pub(crate) struct MonitoredRun {
    cancel: CancellationToken,
    /// Whether it was told to stop, which `cancel` does not say: a run that ends by itself cancels it too, for its tools.
    told: AtomicBool,
    thread: Option<JoinHandle<()>>,
    active: Arc<AtomicBool>,
}

impl MonitoredRun {
    /// Whether it is at work. One whose thread died before it could say that it was over is not.
    pub(crate) fn active(&self) -> bool {
        self.active.load(Ordering::Acquire) && !self.ended()
    }

    /// Tells it to stop. It ends by itself, once its program has and it has looked at the work for the last time.
    pub(crate) fn stop(&self) {
        self.told.store(true, Ordering::Release);
        self.cancel.cancel();
    }

    /// Whether it was told to stop. One that ended by itself was not.
    pub(crate) fn stopped(&self) -> bool {
        self.told.load(Ordering::Acquire)
    }

    /// Whether it was told to stop, or is over, and is still writing down how it ended.
    pub(crate) fn ending(&self) -> bool {
        !self.ended() && (self.cancel.is_cancelled() || !self.active.load(Ordering::Acquire))
    }

    fn ended(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// A run that does only what `job` does with what tells it to stop, for the tests of what makes way for what.
    #[cfg(test)]
    pub(crate) fn for_test(job: impl FnOnce(&CancellationToken) + Send + 'static) -> Self {
        let (cancel, active) = (CancellationToken::new(), Arc::new(AtomicBool::new(true)));
        let (stop, running) = (cancel.clone(), active.clone());
        let thread = thread::spawn(move || {
            job(&stop);
            running.store(false, Ordering::Release);
            ring();
        });
        Self {
            cancel,
            told: AtomicBool::new(false),
            thread: Some(thread),
            active,
        }
    }

    /// A run in progress until it is told to stop.
    #[cfg(test)]
    pub(crate) fn in_progress_for_test() -> Self {
        Self::for_test(|stop| {
            while !stop.is_cancelled() {
                thread::sleep(Duration::from_millis(1));
            }
        })
    }
}

impl Drop for MonitoredRun {
    fn drop(&mut self) {
        self.cancel.cancel();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Starts `job` on a thread of its own, with a runtime of its own, as a run that `cancel` stops.
pub(crate) fn spawn(
    name: &str,
    cancel: CancellationToken,
    job: impl FnOnce(Arc<AtomicBool>, tokio::runtime::Runtime) + Send + 'static,
) -> io::Result<MonitoredRun> {
    let active = Arc::new(AtomicBool::new(true));
    let running = active.clone();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let thread = thread::Builder::new()
        .name(name.to_owned())
        .spawn(move || {
            job(running, runtime);
            ring();
        })?;
    Ok(MonitoredRun {
        cancel,
        told: AtomicBool::new(false),
        thread: Some(thread),
        active,
    })
}

/// The files as a run finds them, which it is held to until it ends.
pub(crate) fn first_look(
    audit: &ReviewIntegrity,
    stop: &CancellationToken,
) -> Result<(), ReviewStage> {
    audit.check(stop).map_err(|_| cut_short(stop))
}

/// Why a look at the files did not end: a run that was stopped found nothing changed.
fn cut_short(stop: &CancellationToken) -> ReviewStage {
    if stop.is_cancelled() {
        ReviewStage::Cancelled
    } else {
        ReviewStage::IntegrityError
    }
}

/// Lets `run` go to its end while the files are watched. A change in them, the server of its tools going away (`gone`)
/// or the cap on how long it lasts cut it short: it is stopped, waited for, and how it was cut is given instead.
pub(crate) async fn held<T>(
    audit: &Arc<ReviewIntegrity>,
    gone: &CancellationToken,
    stop: &CancellationToken,
    run: impl Future<Output = T>,
) -> Result<T, ReviewStage> {
    tokio::pin!(run);
    tokio::select! {
        biased;
        stage = monitor(audit, gone, stop) => {
            // One that had been stopped by then was stopped, whatever else was found.
            let stage = if stop.is_cancelled() { ReviewStage::Cancelled } else { stage };
            stop.cancel();
            run.await;
            Err(stage)
        }
        output = &mut run => Ok(output),
    }
}

/// Whether the files are as the first look left them, now that the program is gone. Stopping the run does not stop this
/// look.
pub(crate) fn unchanged(audit: &ReviewIntegrity) -> bool {
    audit.check(&CancellationToken::new()).is_ok()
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
            if !tokio::task::spawn_blocking(move || audit.check(&cancel))
                .await
                .is_ok_and(|result| result.is_ok())
            {
                return cut_short(stop);
            }
        }
    };
    tokio::select! {
        stage = check => stage,
        () = server.cancelled() => ReviewStage::McpUnavailable,
        () = tokio::time::sleep(LONGEST) => {
            assistants::cut_off("over-the-cap", LONGEST);
            ReviewStage::Error
        }
    }
}
