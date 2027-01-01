//! The background turns: after each version, when the app opens or comes back, and again by itself after one that could not be done.
//! Writing never waits for any of them.

use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use super::round::Turn;
use crate::base::locks::lock;
use crate::cloud;
use crate::engine::Engine;
use crate::store;

/// How often it looks whether there is a new version to upload.
const TICK: Duration = Duration::from_secs(3);

/// The worker of this engine, once started.
#[derive(Default)]
pub(super) struct Handle {
    asks: Option<Sender<()>>,
    /// The space it last looked at: a newly opened one catches up.
    seen: Option<PathBuf>,
}

impl Engine {
    /// Starts the turns with the copy in the background, for as long as there is an engine. The app calls it once.
    ///
    /// # Errors
    /// When the thread cannot start.
    pub fn start_cloud(&self) -> std::io::Result<()> {
        let (asks, asked) = mpsc::channel();
        lock(&self.cloud.inner).worker.asks = Some(asks);
        let weak = self.weak();
        thread::Builder::new()
            .name("vivarium-cloud".to_owned())
            .spawn(move || {
                loop {
                    let mut heard = asked.recv_timeout(TICK);
                    // One turn answers everything asked before it began.
                    while asked.try_recv().is_ok() {
                        heard = Ok(());
                    }
                    let Some(engine) = weak.engine() else { break };
                    match heard {
                        Ok(()) => engine.cloud_catch_up(),
                        Err(RecvTimeoutError::Timeout) => engine.cloud_tick(),
                        Err(RecvTimeoutError::Disconnected) => break,
                    }
                }
            })
            .map(drop)
    }

    /// The app came back to the front, or «Poner al día»: catches up in the background.
    pub fn cloud_come_back(&self) {
        if let Some(asks) = &lock(&self.cloud.inner).worker.asks {
            let _ = asks.send(());
        }
    }

    /// Does what is due by itself: catches up with a space just opened, uploads a new version, or tries again.
    pub(crate) fn cloud_tick(&self) {
        let Ok(root) = self.root() else { return };
        if self.go_on_bringing(&root, false) {
            return;
        }
        let Some(settings) = self.connected(&root) else {
            return;
        };
        let (last, new) = {
            let mut inner = lock(&self.cloud.inner);
            let new = inner.worker.seen.as_ref() != Some(&root);
            inner.worker.seen = Some(root.clone());
            (inner.last_of(&root), new)
        };
        if new || last.retries() {
            self.cloud_catch_up();
        } else if last.state == Turn::Done
            && cloud::commit_at(&store::cloud_git(&root), "HEAD") != settings.pushed
        {
            self.cloud_upload();
        }
    }
}
