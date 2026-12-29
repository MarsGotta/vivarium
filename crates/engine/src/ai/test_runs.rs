//! Every kind of run's server, made as the run makes it, for the tests that hold what an agent is told
//! and handed. A new kind of run goes here, so that it is held to the same.

use std::sync::Arc;

use tokio_util::sync::CancellationToken;

use super::server::Vivarium;
use super::view_marks::Ask;
use super::{canon, chat, close, lessons, migration, presence, review};
use crate::agent::{Group, Rejection};
use crate::error::EngineError;

/// The long text some reads of a close hand over, so that they page too.
fn pages_of(line: &str) -> String {
    line.repeat(1_500)
}

fn no<T>() -> Result<T, EngineError> {
    Err(EngineError::Invalid("not in this test".to_owned()))
}

fn close_scope(branch: &str, readable: Vec<String>) -> Arc<close::Scope> {
    Arc::new(close::Scope {
        branch: branch.to_owned(),
        stop: CancellationToken::new(),
        write: Box::new(|_, _| no()),
        voice: Box::new(|_, _| no()),
        read_voice: Box::new(|_| {
            Ok(serde_json::json!({ "current": pages_of("Frases cortas. ") }).to_string())
        }),
        plan: None,
        practice: Some((
            Box::new(|_| Ok(pages_of("Practico el ritmo de los diálogos.\n"))),
            Box::new(|_, _| no()),
        )),
        decision: Box::new(|_, _| no()),
        readable,
        function: Box::new(|_, _| no()),
        discovery: Box::new(|_, _| no()),
        withdraw: Box::new(|_, _| no()),
    })
}

fn review_target(branch: &str) -> review::ReviewTarget {
    review::ReviewTarget {
        consistency: false,
        work_id: String::new(),
        branch_id: branch.to_owned(),
        body_revision: String::new(),
        selection: None,
        lenses: Vec::new(),
        discussion: None,
        skip_commented: false,
        copyedit: false,
        reading: None,
        avoid: Vec::new(),
        second_reading: None,
        journal: None,
        watch: None,
    }
}

fn reviewing(base: Vivarium, target: review::ReviewTarget) -> Option<Vivarium> {
    let scope = review::Scope::new(target, CancellationToken::new());
    scope.ready();
    base.for_review(Arc::new(scope))
}

fn chatting(base: Vivarium, branch: &str, drafting: bool, prepare: bool) -> Option<Vivarium> {
    let mut scope = chat::Scope::for_test(branch, "turn");
    scope.drafting = drafting;
    scope.prepare = prepare;
    base.for_chat(Arc::new(scope))
}

/// The runs that answer the author: chat, preparing the team, a draft, both reviews and a reply.
fn editorial(
    base: &Vivarium,
    branch: &str,
    (comment, revision): (&crate::comments::Comment, String),
) -> Option<Vec<(&'static str, Vivarium)>> {
    let mut consistency = review_target(branch);
    consistency.consistency = true;
    consistency.body_revision = revision;
    let mut discussion = review_target(branch);
    discussion.discussion = Some(Arc::new(review::Discussion::new(
        comment.clone(),
        Box::new(|_, _| Ok(())),
    )));
    Some(vec![
        ("chat", chatting(base.apart(), branch, false, false)?),
        ("prepare", chatting(base.apart(), branch, false, true)?),
        ("draft", chatting(base.apart(), branch, true, false)?),
        ("review", reviewing(base.apart(), review_target(branch))?),
        ("consistency", reviewing(base.apart(), consistency)?),
        ("discussion", reviewing(base.apart(), discussion)?),
    ])
}

/// The runs that only propose: the close and what runs beside it.
fn proposing(
    base: &Vivarium,
    branch: &str,
    files: Vec<(String, &'static str)>,
) -> Option<Vec<(&'static str, Vivarium)>> {
    let stop = CancellationToken::new;
    let migration = migration::Scope {
        folder: "bible".to_owned(),
        files,
        stop: stop(),
        write: Box::new(|_| no()),
    };
    let canon = canon::Scope {
        document: String::new(),
        stop: stop(),
        write: Box::new(|_| no()),
    };
    let rejected = Rejection {
        quote: pages_of("la marea "),
        proposed: "la pleamar".to_owned(),
        ..Rejection::default()
    };
    let groups = vec![Group {
        label: "voz".to_owned(),
        rejected: vec![rejected.clone(), rejected],
    }];
    Some(vec![
        (
            "close",
            base.apart().for_close(close_scope(branch, Vec::new()))?,
        ),
        (
            "propagation",
            base.apart()
                .for_propagation(close_scope(branch, vec![branch.to_owned()]))?,
        ),
        ("canon", base.apart().for_canon(Arc::new(canon))?),
        (
            "migration",
            base.apart().for_migration(Arc::new(migration))?,
        ),
        (
            "presence",
            presence::checking(base.apart(), vec![branch.to_owned()], Box::new(|_| no()))?,
        ),
        (
            "lessons",
            lessons::checking(base.apart(), groups, Box::new(|_| no()))?,
        ),
    ])
}

fn marking(base: &Vivarium, ask: Ask, document: String) -> Option<Vivarium> {
    let (server, _) = super::view_marks::serving(
        base.apart(),
        ask,
        Box::new(move || Ok(document.clone())),
        Box::new(|_| no()),
    )?;
    Some(server)
}

/// What the run called `name` is asked, for the runs whose words a function of their own builds.
pub(crate) fn prompts(name: &str, branch: &str) -> String {
    match name {
        "close" => close::prompt(&close_scope(branch, Vec::new()), true, ""),
        "lessons" => format!(
            "{}\n{}",
            lessons::prompt(&[]),
            lessons::corrections_prompt(&[])
        ),
        "marks" => super::view_marks::prompt("Tono"),
        "example" => super::view_marks::example_prompt("Tono", 1, "Nora", "Ejemplo"),
        _ => String::new(),
    }
}

/// What the servers are made over.
pub(crate) struct Made<'a> {
    /// The work's tools, as the engine keeps them.
    pub(crate) base: &'a Vivarium,
    /// The part every run is about.
    pub(crate) branch: &'a str,
    /// The saved body of that part, as a continuity check keeps it.
    pub(crate) revision: String,
    /// The comment a reply is about.
    pub(crate) comment: &'a crate::comments::Comment,
    /// The files a bring-in reads.
    pub(crate) files: Vec<(String, &'static str)>,
    /// The document whose view is prepared.
    pub(crate) document: String,
}

/// One server of each kind of run, each with nothing read yet.
pub(crate) fn all(made: Made<'_>) -> Option<Vec<(&'static str, Vivarium)>> {
    let mut runs = editorial(made.base, made.branch, (made.comment, made.revision))?;
    runs.extend(proposing(made.base, made.branch, made.files)?);
    let example = Ask::Example {
        block: 1,
        name: "Nora".to_owned(),
        lead: "Ejemplo".to_owned(),
    };
    runs.push((
        "marks",
        marking(made.base, Ask::Marks, made.document.clone())?,
    ));
    runs.push(("example", marking(made.base, example, made.document)?));
    Some(runs)
}
