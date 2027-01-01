//! A randomized model of a phone and its Mac: each seed is a list of what the author does on either side (writing, moving, renaming,
//! deciding on notes, choosing on the sheets) with syncs in between, some cut at a call, some with her saving while they run, some
//! with an app closed between two of its writes. Every sentence and note carries a marker of its own. After each sync the model checks
//! that none is lost, doubled or brought back, that she is asked only about what both sides changed, and that quiet syncs leave both
//! sides the same and do nothing more. A failure prints its seed and the shortest list of steps found that still fails the same way.
//!
//! A few fixed seeds run with the other tests. To look further, in a shell:
//! `VIVARIUM_LIVES=2000 VIVARIUM_LIVES_FROM=100000 cargo test -p vivarium-engine --lib many_random_lives -- --ignored --nocapture`.
//! `VIVARIUM_LIVES_LENGTH` is how many steps each has.

mod checks;
mod life;

use std::time::Instant;

use life::Life;

use super::*;

/// How long the lives that run with the other tests may take to start.
const BUDGET: Duration = Duration::from_secs(20);
/// How long a failure may take to be made short.
const SHORTENING: Duration = Duration::from_secs(90);
const STEPS: usize = 14;
const AT_ONCE: usize = 8;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n.max(1) as u64).unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum On {
    Phone,
    Mac,
}

const BOTH: [On; 2] = [On::Phone, On::Mac];

/// How a part's paragraphs change.
#[derive(Clone, Copy, Debug)]
enum Edit {
    Insert,
    Rewrite,
    Append,
    TakeOut,
    Swap,
}

/// Where a part's file goes.
#[derive(Clone, Copy, Debug)]
enum To {
    Beside,
    Folder,
    /// The same name with its first letter in the other case.
    OtherCase,
}

/// What happens. The numbers are read against what is there when the step runs, so a list with steps taken out still means something.
#[derive(Clone, Copy, Debug)]
enum Step {
    /// Changes a part, by the editor when true, or as another program does.
    Write(On, Edit, usize, usize, bool),
    Create(On),
    Delete(On, usize),
    Move(On, usize, To),
    RenameWork(On),
    Note(On, usize),
    Decide(On, usize, usize),
    Choose(usize, bool),
    ChooseNote(usize, bool),
    Version(On, bool),
    /// She opens a part, and types in it when true.
    Open(On, usize, bool),
    Leave(On),
    /// The app of a side closes and opens again: she quits it when true, and otherwise it just stops.
    Restart(On, bool),
    /// Two recordings, which need a round of a sync each.
    Record(On),
    Sync,
    /// The connection drops at a call, before the Mac does it or after: one of all the calls, or, when the first is true, of those that
    /// begin a round.
    CutSync(bool, usize, bool),
    /// She opens another space on the Mac when a round begins, and then goes back to hers.
    OtherSpace(usize),
    /// She saves a part while a call is on its way, by the editor when true.
    SyncWhile(On, usize, usize, bool),
    /// The app of a side closes before one of its writes.
    Closes(On, usize),
    Quiet,
}

fn write_step(rng: &mut Rng, on: On) -> Step {
    let edit = match rng.below(12) {
        0..=3 => Edit::Insert,
        4..=6 => Edit::Rewrite,
        7..=8 => Edit::Append,
        9..=10 => Edit::TakeOut,
        _ => Edit::Swap,
    };
    Step::Write(
        on,
        edit,
        rng.below(1000),
        rng.below(1000),
        rng.below(2) == 0,
    )
}

fn file_step(rng: &mut Rng, on: On) -> Step {
    let which = rng.below(1000);
    match rng.below(12) {
        0..=2 => Step::Create(on),
        3..=5 => Step::Delete(on, which),
        6..=7 => Step::Move(on, which, To::Beside),
        8..=9 => Step::Move(on, which, To::Folder),
        10 => Step::Move(on, which, To::OtherCase),
        _ => Step::RenameWork(on),
    }
}

fn other_step(rng: &mut Rng, on: On) -> Step {
    let (which, hers) = (rng.below(1000), rng.below(2) == 0);
    match rng.below(20) {
        0..=2 => Step::Note(on, which),
        3..=5 => Step::Decide(on, which, rng.below(3)),
        6..=8 => Step::Choose(which, hers),
        9 => Step::ChooseNote(which, hers),
        10..=11 => Step::Version(on, hers),
        12..=14 => Step::Open(on, which, which % 3 == 0),
        15..=16 => Step::Leave(on),
        17 => Step::Record(on),
        _ => Step::Restart(on, hers),
    }
}

fn sync_step(rng: &mut Rng, on: On) -> Step {
    let at = rng.below(14);
    let half = rng.below(2) == 0;
    match rng.below(14) {
        0..=4 => Step::Sync,
        5..=7 => Step::CutSync(false, at, half),
        8 => Step::CutSync(true, at % 5, half),
        9..=10 => Step::SyncWhile(on, at.min(9), rng.below(1000), half),
        11 => Step::Closes(on, rng.below(8)),
        12 => Step::OtherSpace(at % 5),
        _ => Step::Quiet,
    }
}

fn steps_of(seed: u64, length: usize) -> Vec<Step> {
    let mut rng = Rng(seed.wrapping_mul(0x1234_5678_9abc_def1));
    (0..length)
        .map(|_| {
            let on = BOTH[rng.below(2)];
            match rng.below(100) {
                0..=34 => write_step(&mut rng, on),
                35..=48 => file_step(&mut rng, on),
                49..=69 => other_step(&mut rng, on),
                _ => sync_step(&mut rng, on),
            }
        })
        .collect()
}

#[derive(Debug)]
struct Failure {
    kind: String,
    detail: String,
}

fn fail(kind: &str, detail: impl Into<String>) -> Box<dyn Error> {
    Box::new(Failure {
        kind: kind.to_owned(),
        detail: detail.into(),
    })
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.kind, self.detail)
    }
}

impl Error for Failure {}

impl From<Box<dyn Error>> for Failure {
    fn from(error: Box<dyn Error>) -> Self {
        match error.downcast::<Failure>() {
            Ok(failure) => *failure,
            Err(error) => Failure {
                kind: "step".to_owned(),
                detail: error.to_string(),
            },
        }
    }
}

/// How many lives ended before their time because the app told her that a part stays beside another it could be.
static TOLD_TWICE: AtomicUsize = AtomicUsize::new(0);

/// Lives one life, and says what broke in it and all that happened.
async fn live(steps: &[Step]) -> Result<(), (Failure, Vec<String>)> {
    let mut life = Life::begin().await.map_err(|e| (e.into(), Vec::new()))?;
    for step in steps {
        life.log.push(format!("{step:?}"));
        if let Err(error) = life.step(*step).await {
            return Err((error.into(), life.log));
        }
        if life.told_twice {
            TOLD_TWICE.fetch_add(1, Ordering::Relaxed);
            return Ok(());
        }
    }
    life.log.push("the end".to_owned());
    match life.end().await {
        Ok(()) => Ok(()),
        Err(error) => Err((error.into(), life.log)),
    }
}

/// Lives a life in a runtime of its own, so that an app that closes in it takes nothing else with it.
fn live_apart(steps: &[Step]) -> Result<(), (Failure, Vec<String>)> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build();
    match runtime {
        Ok(runtime) => runtime.block_on(live(steps)),
        Err(error) => Err((Box::<dyn Error>::from(error).into(), Vec::new())),
    }
}

/// Takes steps out while the life still fails the same way and there is time.
fn shorten(mut steps: Vec<Step>, kind: &str) -> Vec<Step> {
    let until = Instant::now() + SHORTENING;
    let mut size = steps.len() / 2;
    while size > 0 {
        let mut at = 0;
        while at < steps.len() && Instant::now() < until {
            let mut fewer = steps.clone();
            fewer.drain(at..(at + size).min(steps.len()));
            if matches!(live_apart(&fewer), Err((failure, _)) if failure.kind == kind) {
                steps = fewer;
            } else {
                at += size;
            }
        }
        size /= 2;
    }
    steps
}

/// What a failed life shows: its seed, what broke, and the shortest list of steps found, with what happened at each.
fn told(seed: u64, steps: Vec<Step>, failure: &Failure) -> String {
    let steps = shorten(steps, &failure.kind);
    let log = match live_apart(&steps) {
        Err((failure, log)) => format!("{}\n    => {failure}", log.join("\n    ")),
        Ok(()) => format!("it did not fail again: {steps:?}"),
    };
    format!(
        "seed {seed}: {failure}\n  shortest, {} steps:\n    {log}",
        steps.len()
    )
}

/// Lives these seeds, some at once, starting none once the time is over. Says how many were lived, and what failed.
fn lives(
    seeds: std::ops::Range<u64>,
    length: usize,
    budget: Duration,
) -> (usize, Vec<(u64, Failure)>) {
    let until = Instant::now() + budget;
    let next = std::sync::Mutex::new(seeds);
    let take = || next.lock().ok()?.next();
    let worker = || {
        let (mut lived, mut failed) = (0, Vec::new());
        while Instant::now() < until
            && let Some(seed) = take()
        {
            lived += 1;
            if let Err((failure, _)) = live_apart(&steps_of(seed, length)) {
                failed.push((seed, failure));
            }
        }
        (lived, failed)
    };
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..AT_ONCE).map(|_| scope.spawn(worker)).collect();
        let mut all = (0, Vec::new());
        for (lived, failed) in workers.into_iter().filter_map(|one| one.join().ok()) {
            all.0 += lived;
            all.1.extend(failed);
        }
        all.1.sort_by_key(|(seed, _)| *seed);
        all
    })
}

#[test]
fn random_lives_of_a_phone_and_its_mac_lose_nothing() -> Test {
    let (lived, failed) = lives(0..60, STEPS, BUDGET);
    assert!(lived > 0, "no life was lived");
    if let Some((seed, failure)) = failed.first() {
        let told = told(*seed, steps_of(*seed, STEPS), failure);
        return Err(format!("{} of {lived} lives failed; {told}", failed.len()).into());
    }
    Ok(())
}

fn number(name: &str, otherwise: u64) -> u64 {
    let said = std::env::var(name).ok();
    said.and_then(|text| text.parse().ok()).unwrap_or(otherwise)
}

#[test]
#[ignore = "a long search, with the seeds its environment says"]
fn many_random_lives_of_a_phone_and_its_mac_lose_nothing() {
    let (from, count) = (
        number("VIVARIUM_LIVES_FROM", 1000),
        number("VIVARIUM_LIVES", 500),
    );
    let length = usize::try_from(number("VIVARIUM_LIVES_LENGTH", STEPS as u64)).unwrap_or(STEPS);
    let (lived, failed) = lives(from..from + count, length, Duration::from_secs(86_400));
    println!(
        "{lived} lives of {length} steps from {from}, {} failed",
        failed.len()
    );
    let told_twice = TOLD_TWICE.load(Ordering::Relaxed);
    println!("{told_twice} ended when she was told that a part was there twice");
    let mut kinds: BTreeMap<&str, Vec<&(u64, Failure)>> = BTreeMap::new();
    for one in &failed {
        kinds.entry(&one.1.kind).or_default().push(one);
    }
    for (kind, all) in kinds {
        let seeds: Vec<u64> = all.iter().take(20).map(|(seed, _)| *seed).collect();
        println!("\n== {kind}: {} lives, {seeds:?}", all.len());
        for (seed, failure) in all.iter().take(2).copied() {
            println!("{}", told(*seed, steps_of(*seed, length), failure));
        }
    }
    assert!(
        failed.is_empty(),
        "some life lost, doubled or brought back her text"
    );
}
