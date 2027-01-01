//! The small runs that propose a preference for the author's review tray: one over the rejections of a
//! part she closed, one over the corrections she made to what the team proposed. Each is asked at a
//! natural close and never runs beside another editorial run: when one is active, the request waits in a
//! queue and starts as soon as nothing runs. Whatever she starts herself comes first (a chat question, a
//! review, a check, a draft, a close, a root fill): a preference run in progress then stops and waits
//! again, unless it already put a proposal in her tray, and then what it read is not read again. What a run
//! proposes only ever waits in her tray.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use crate::base::error::EngineError;
use crate::base::random;
use crate::store::{self, Directory, layout};
use crate::team::closing::Group;
use crate::team::memory::{self, Stored, TrayExample, TrayKind, TrayOperation};
use crate::team::runs::lessons;

/// How long the queue waits for a run to end before it looks again, for the runs that ring no bell.
pub(crate) const LOOK_AGAIN: Duration = Duration::from_secs(1);

/// What a preference run reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Lessons {
    /// The rejections of a part she closed, by label.
    Close { branch: String, groups: Vec<Group> },
    /// The corrections no run has read yet.
    Corrections,
}

/// The preference runs that wait, the one that runs, and whether a thread waits for the runs to end.
#[derive(Default)]
pub(crate) struct Queue {
    pub(crate) waiting: Vec<(String, Lessons)>,
    pub(crate) running: Option<Running>,
    pub(crate) watching: bool,
}

/// The preference run in progress: the work, what it reads, and whether it has proposed anything yet.
pub(crate) struct Running {
    pub(crate) work: String,
    pub(crate) lessons: Lessons,
    pub(crate) proposed: Arc<AtomicBool>,
}

/// What a run's writer needs to tell that the run has proposed: the flag the queue reads, and the
/// corrections it was given, which are read once it proposes.
#[derive(Default)]
pub(crate) struct Proposing {
    pub(crate) proposed: Arc<AtomicBool>,
    pub(crate) read: Vec<String>,
}

impl Queue {
    /// What waits, in order, for the tests of the queue.
    #[cfg(test)]
    pub(crate) fn waiting(&self) -> &[(String, Lessons)] {
        &self.waiting
    }

    /// A run in progress, as the tests put one: what it reads, and the flag that tells it proposed.
    #[cfg(test)]
    pub(crate) fn running_for_test(&mut self, work: &str, lessons: Lessons) -> Arc<AtomicBool> {
        let proposed = Arc::new(AtomicBool::new(false));
        self.running = Some(Running {
            work: work.to_owned(),
            lessons,
            proposed: proposed.clone(),
        });
        proposed
    }
}

/// A rule the run proposes, as the tray keeps it until she decides: its words, and its before and after.
pub(crate) fn rule_item(
    asked: lessons::Preference,
    origin: &str,
    by: &str,
    created: String,
) -> Result<Stored, EngineError> {
    let rule = asked.rule.split_whitespace().collect::<Vec<_>>().join(" ");
    Ok(Stored {
        id: random::uuid()?,
        kind: TrayKind::Preference,
        target: "preference".to_owned(),
        operation: TrayOperation::Add,
        title: rule.clone(),
        label: asked.label,
        text: rule,
        source: origin.to_owned(),
        by: by.to_owned(),
        from_archive: false,
        created,
        valid_from: None,
        valid_from_hash: None,
        root: None,
        base: None,
        offered: false,
        example: Some(TrayExample {
            before: asked.before,
            after: asked.after,
            scene: asked.scene.unwrap_or_default(),
        }),
    })
}

pub(crate) fn missing() -> EngineError {
    EngineError::Invalid("the work is no longer open".to_owned())
}

/// What the run is asked: the groups, the corrections it reads, the prompt and where its rules come from.
pub(crate) fn asked_of(
    lessons: &Lessons,
    work: &Directory,
) -> (Vec<Group>, Vec<String>, String, String) {
    match lessons {
        Lessons::Close { branch, groups } => (
            groups.clone(),
            Vec::new(),
            lessons::prompt(groups),
            format!("Cierre de {branch}"),
        ),
        Lessons::Corrections => {
            // Read while nothing is being saved: a save takes the file aside for an instant.
            let _files = store::review::lock_at(work);
            let (groups, read) = memory::waiting_corrections(work);
            let prompt = lessons::corrections_prompt(&groups);
            let origin = format!("Correcciones en {}", layout::folder_name(work.path()));
            (groups, read, prompt, origin)
        }
    }
}
