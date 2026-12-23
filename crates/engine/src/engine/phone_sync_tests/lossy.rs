//! A Mac whose answers can be lost at any step of a sync, for the tests of a connection that drops, and small helpers for the others.

use std::sync::Mutex;

use super::*;

pub(in crate::engine) const P1: &str = "work/branches/part-1.md";

/// A Mac whose engine can be swapped and whose answers can be lost.
pub(in crate::engine) struct Lossy {
    pub(in crate::engine) engine: Mutex<Engine>,
    pub(in crate::engine) plan: Mutex<Plan>,
}

/// Which calls of the phone's.
pub(in crate::engine) type Which = fn(&Call) -> bool;

/// Something that happens in the middle of a sync.
pub(in crate::engine) type Happens = Box<dyn FnOnce() + Send>;

/// What happens to the next sync.
#[derive(Default)]
pub(in crate::engine) struct Plan {
    /// Loses the call with this number, counting from 0 the ones `Which` accepts, before the Mac does it or, when true, after.
    pub(in crate::engine) cut: Option<(Which, usize, bool)>,
    pub(in crate::engine) seen: usize,
    /// Happens once, before the first call `Which` accepts.
    pub(in crate::engine) before: Option<(Which, Happens)>,
    /// Happens once, before the call with this number, counting from 0 the ones `Which` accepts.
    pub(in crate::engine) at: Option<(Which, usize, Happens)>,
    /// Happens once, when the call with this number, counting them all, arrives.
    pub(in crate::engine) during: Option<(usize, Happens)>,
    pub(in crate::engine) calls: usize,
    /// Once cut, the connection stays cut until the plan changes.
    pub(in crate::engine) dead: bool,
}

/// What to do with one call: something that happens first, whether its answer is lost, and whether the Mac does it all the same.
type Fate = (Option<Happens>, bool, bool);

impl Plan {
    fn happens_at(&mut self, call: &Call) -> Option<Happens> {
        let (_, left, _) = self.at.as_mut().filter(|(which, ..)| which(call))?;
        if *left == 0 {
            return self.at.take().map(|(.., run)| run);
        }
        *left -= 1;
        None
    }

    fn fate_of(&mut self, call: &Call) -> Fate {
        let mut happens = None;
        if self.before.as_ref().is_some_and(|(which, _)| which(call)) {
            happens = self.before.take().map(|(_, run)| run);
        }
        happens = self.happens_at(call).or(happens);
        let number = self.calls;
        self.calls += 1;
        if self.during.as_ref().is_some_and(|(nth, _)| *nth == number) {
            happens = self.during.take().map(|(_, run)| run);
        }
        let Some((_, nth, done_first)) = self.cut.filter(|(which, _, _)| which(call)) else {
            return (happens, false, true);
        };
        self.seen += 1;
        if self.seen <= nth {
            return (happens, false, true);
        }
        self.cut = None;
        self.dead = true;
        (happens, true, done_first)
    }
}

impl SyncHost for Lossy {
    fn serve(&self, context: &SyncContext<'_>, call: Call) -> Reply {
        let (Ok(engine), Ok(mut plan)) = (self.engine.lock().map(|e| e.clone()), self.plan.lock())
        else {
            return Reply::refused("lost");
        };
        if plan.dead {
            return Reply::refused("lost");
        }
        let (happens, lost, done) = plan.fate_of(&call);
        drop(plan);
        if let Some(run) = happens {
            run();
        }
        let reply = done.then(|| engine.serve(context, call));
        reply
            .filter(|_| !lost)
            .unwrap_or_else(|| Reply::refused("lost"))
    }

    fn serve_ai(
        &self,
        context: &crate::mac_ai::AiContext<'_>,
        call: crate::mac_ai::AiCall,
    ) -> crate::mac_ai::AiReply {
        let lost = self.plan.lock().map_or(true, |plan| plan.dead);
        match self.engine.lock().map(|e| e.clone()) {
            Ok(engine) if !lost => engine.serve_ai(context, call),
            _ => crate::mac_ai::AiReply::refused("lost"),
        }
    }
}

/// A world whose phone has made its first copy, and whose connection drops when the test says.
pub(in crate::engine) async fn lossy() -> Result<(World, Arc<Lossy>), Box<dyn Error>> {
    let (world, host) = not_met().await?;
    world.sync().await?;
    Ok((world, host))
}

/// The same before the first sync.
pub(in crate::engine) async fn not_met() -> Result<(World, Arc<Lossy>), Box<dyn Error>> {
    let mut kept = None;
    let world = world_with(|engine| {
        let host = Arc::new(Lossy {
            engine: Mutex::new(engine),
            plan: Mutex::new(Plan::default()),
        });
        kept = Some(Arc::clone(&host));
        host
    })
    .await?;
    Ok((world, kept.ok_or("no host")?))
}

impl Lossy {
    pub(in crate::engine) fn plans(&self, next: Plan) {
        if let Ok(mut plan) = self.plan.lock() {
            *plan = next;
        }
    }

    /// Whether the connection was cut as planned.
    pub(in crate::engine) fn was_cut(&self) -> bool {
        self.plan.lock().is_ok_and(|plan| plan.dead)
    }

    /// Runs a sync whose connection drops at a call, and mends the connection.
    pub(in crate::engine) async fn cut(
        &self,
        world: &World,
        (which, nth, after): (Which, usize, bool),
    ) -> Test {
        self.plans(Plan {
            cut: Some((which, nth, after)),
            ..Plan::default()
        });
        let cut = world.sync().await;
        assert!(cut.is_err(), "the sync was meant to be cut: {cut:?}");
        self.plans(Plan::default());
        Ok(())
    }
}

/// How many worlds a test tells its story in at once.
const AT_ONCE: usize = 6;

/// Tells the same story once for each point, each in a world of its own, some at once.
pub(in crate::engine) fn at_each<P: Copy + Send + std::fmt::Debug, F: Future<Output = Test>>(
    points: impl IntoIterator<Item = P>,
    story: impl Fn(P) -> F + Sync,
) -> Test {
    let points = Mutex::new(points.into_iter().collect::<Vec<P>>());
    let failed = Mutex::new(Vec::new());
    let next = || points.lock().ok()?.pop();
    let tell = || {
        while let Some(point) = next() {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build();
            let told = runtime
                .map_err(Into::into)
                .and_then(|runtime| runtime.block_on(story(point)));
            if let (Err(error), Ok(mut failed)) = (told, failed.lock()) {
                failed.push(format!("{point:?}: {error}"));
            }
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..AT_ONCE {
            scope.spawn(tell);
        }
    });
    let failed = failed.into_inner().unwrap_or_default();
    if failed.is_empty() {
        return Ok(());
    }
    Err(failed.join("\n").into())
}

pub(in crate::engine) fn reads(call: &Call) -> bool {
    matches!(call, Call::Read { .. })
}

pub(in crate::engine) fn syncs(call: &Call) -> bool {
    matches!(call, Call::Sync { .. })
}

pub(in crate::engine) fn notes(call: &Call) -> bool {
    matches!(call, Call::Notes { .. })
}

/// Another program changes some words of the first part.
pub(in crate::engine) fn swap(side: &Side, from: &str, to: &str) -> Test {
    let text = side.text(P1)?;
    assert!(text.contains(from), "{from:?} not in {text}");
    fs::write(side.path(P1), text.replace(from, to))?;
    Ok(())
}

/// Vivarium saves a paragraph of the first part, as when she types.
pub(in crate::engine) fn save(side: &Side, paragraph: usize, text: &str) -> Test {
    let shown = side.engine.open_branch("work", PART)?;
    save_over(side, shown, paragraph, text)
}

/// Saves a paragraph over what the editor shows.
pub(in crate::engine) fn save_over(
    side: &Side,
    shown: crate::payload::BranchView,
    paragraph: usize,
    text: &str,
) -> Test {
    use crate::payload::{Block, BlockEdit, Run};
    let revision = shown.revision.clone();
    let mut edits: Vec<BlockEdit> = shown
        .blocks
        .into_iter()
        .map(Block::unchanged_edit)
        .collect();
    edits[paragraph] = BlockEdit::Paragraph {
        id: Some(format!("b{paragraph}")),
        runs: vec![Run {
            text: text.to_owned(),
            ..Default::default()
        }],
    };
    side.engine
        .save_branch("work", PART, edits, &revision, false, None)?;
    Ok(())
}

/// What the sheets show of the texts that wait: her passages and the Mac's.
pub(in crate::engine) fn shown(world: &World) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let conflicts = world.phone.engine.sync_state()?.conflicts;
    let hunks = conflicts.into_iter().flat_map(|conflict| conflict.hunks);
    Ok(hunks.map(|hunk| (hunk.phone, hunk.mac)).collect())
}

/// Something that did not travel: where, why, and whether it is so on the Mac.
type Stayed = (String, String, bool);

/// What the phone tells her that did not travel.
pub(in crate::engine) fn left(world: &World) -> Result<Vec<Stayed>, Box<dyn Error>> {
    let left = world.phone.engine.sync_state()?.left;
    Ok(left
        .into_iter()
        .map(|one| (one.path, one.reason, one.on_the_mac))
        .collect())
}

pub(in crate::engine) fn one_left(path: &str, reason: &str, on_the_mac: bool) -> Stayed {
    (path.to_owned(), reason.to_owned(), on_the_mac)
}

/// The side a story is about, the phone when true, and the other one.
pub(in crate::engine) fn sides(world: &World, on_the_phone: bool) -> (&Side, &Side) {
    if on_the_phone {
        (&world.phone, &world.mac)
    } else {
        (&world.mac, &world.phone)
    }
}

/// A text of a side holds all these words.
pub(in crate::engine) fn says(side: &Side, path: &str, words: &[&str]) -> Test {
    let text = side.text(path)?;
    for words in words {
        assert!(text.contains(words), "{words:?} not in {path}: {text}");
    }
    Ok(())
}

/// She is asked about nothing, and there is nothing to say.
pub(in crate::engine) fn assert_settled(world: &World) -> Test {
    let sheet = shown(world)?;
    assert!(sheet.is_empty(), "she is asked about {sheet:?}");
    assert_eq!(left(world)?, []);
    Ok(())
}

/// A part with one paragraph.
pub(in crate::engine) fn part(paragraph: &str) -> String {
    format!("---\ntype: Branch\nx-vivarium-level: part\n---\n\n{paragraph}\n")
}

/// Every path of a side that is not hidden.
pub(in crate::engine) fn paths(side: &Side) -> Result<Vec<String>, Box<dyn Error>> {
    Ok(tree(side.root.path())?.into_keys().collect())
}

/// Both sides hold the same, nothing waits for her, and nothing is left to say.
pub(in crate::engine) async fn assert_quiet(world: &World) -> Test {
    let head = git(world.mac.root.path(), &["rev-parse", "HEAD"])?;
    let report = world.sync().await?;
    assert_eq!(
        (
            report.taken,
            report.received,
            report.removed,
            report.conflicts
        ),
        (0, 0, 0, 0)
    );
    assert_eq!(tree(world.phone.root.path())?, tree(world.mac.root.path())?);
    let log = git(
        world.mac.root.path(),
        &["log", "-9", "--name-status", "--format=%h (%p) %s"],
    )?;
    let now = git(world.mac.root.path(), &["rev-parse", "HEAD"])?;
    assert_eq!(now, head, "a quiet sync recorded something: {log}");
    Ok(())
}
