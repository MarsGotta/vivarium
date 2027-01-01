//! «Descubrimientos» over a work of four episodes with two parts each, in the invented story of the
//! Tidewater fixtures, and over an invented guide of sewing.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::thread::sleep;
use std::time::Duration;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::roots::payload::RootEdits;
use crate::store::{self, Directory, Store};
use crate::story::discoveries::{
    Discoveries, DiscoveryChange, DiscoveryMoment, LookKind, MomentWhen, Stands, TraceKind,
};
use crate::story::metrics_aside::AsideChange;
use crate::team::api::tests::tool_server::text;
use crate::team::closing::{DiscoveryProposal, Record};
use crate::team::payload::CloseDecision;
use crate::tree::api::tests::kits::becomes_verse;
use crate::tree::payload::BranchMove;

type Test = Result<(), Box<dyn Error>>;

const WORK: &str = "tidewater";
const KEY: &str = "roots/secrets/key.md";
const NAME: &str = "Quién lo sabe";
const THEO: &str = "roots/characters/theo.md";
const LENA: &str = "roots/characters/lena.md";

fn part(episode: u32, part: u32) -> String {
    format!("branches/e{episode}/ch-{episode}/part-{part}.md")
}

fn write(work: &Path, path: &str, text: &str) -> Test {
    let file = work.join(path);
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(file, text)?;
    Ok(())
}

fn branch(level: &str, order: u32, status: &str, text: &str) -> String {
    let number = if level == "part" {
        String::new()
    } else {
        format!("x-vivarium-number: {order}\n")
    };
    format!(
        "---\ntype: Branch\nx-vivarium-level: {level}\nstatus: {status}\nx-vivarium-order: {order}\n{number}---\n\n{text}\n"
    )
}

/// Four episodes of two parts: the first two published, the third being written at its first part.
fn story(work: &Path, texts: &[((u32, u32), &str)]) -> Test {
    for episode in 1..=4 {
        let status = if episode < 3 { "stable" } else { "draft" };
        write(
            work,
            &format!("branches/e{episode}/branch.md"),
            &branch("episode", episode, status, ""),
        )?;
        let chapter = format!("branches/e{episode}/ch-{episode}/branch.md");
        write(work, &chapter, &branch("chapter", episode, status, ""))?;
        for number in 1..=2 {
            let text = texts
                .iter()
                .find(|(at, _)| *at == (episode, number))
                .map_or("Una tarde tranquila.", |(_, text)| text);
            write(
                work,
                &part(episode, number),
                &branch("part", number, status, text),
            )?;
        }
    }
    sleep(Duration::from_millis(20));
    let now = fs::read_to_string(work.join(part(3, 1)))?;
    write(work, &part(3, 1), &now)
}

fn root(kind: &str, title: &str, rest: &str) -> String {
    format!("---\ntype: {kind}\ntitle: {title}\n{rest}---\n\nTexto.\n")
}

fn knowing(values: &str) -> String {
    format!("x-vivarium-properties:\n  - name: {NAME}\n    holds: who-knows\n    values:\n{values}")
}

fn href(episode: u32, number: u32) -> String {
    format!("../../{}", part(episode, number))
}

fn git(folder: &Path, args: &[&str]) -> Test {
    Command::new("git")
        .args(["-c", "user.name=A", "-c", "user.email=a@example.invalid"])
        .args(args)
        .current_dir(folder)
        .output()?;
    Ok(())
}

struct Open {
    _space: tempfile::TempDir,
    engine: Engine,
    work: PathBuf,
}

fn open(build: impl FnOnce(&Path) -> Test) -> Result<Open, Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    write(
        space.path(),
        "vivarium.yml",
        "vivarium: 1\nkind: author-space\n",
    )?;
    let work = space.path().join(WORK);
    write(
        &work,
        "index.md",
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: serial\n---\n",
    )?;
    build(&work)?;
    git(space.path(), &["init", "-q", "-b", "main"])?;
    git(space.path(), &["add", "-A"])?;
    git(space.path(), &["commit", "-q", "-m", "First"])?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00Z".to_owned())?;
    engine.open_space(space.path());
    engine.open_work(WORK)?;
    engine.serve_work(WORK);
    Ok(Open {
        _space: space,
        engine,
        work,
    })
}

/// The reader and Nora know since the first episode; Theo only suspects and Lena waits.
fn key_story() -> Result<Open, Box<dyn Error>> {
    open(|work| {
        story(work, &[((1, 2), "La llave quedó en el cajón.")])?;
        write(
            work,
            "roots/characters/theo.md",
            &root("Character", "Theo", ""),
        )?;
        write(
            work,
            "roots/characters/lena.md",
            &root("Character", "Lena", ""),
        )?;
        let values = format!(
            "      - {{ who: reader, value: knows, since: {one} }}\n      - {{ who: ../characters/theo.md, value: suspects, since: {two}, planned: {{ value: knows, in: {four} }} }}\n      - {{ who: ../characters/lena.md, value: not-yet }}\n",
            one = href(1, 2),
            two = href(3, 1),
            four = href(4, 2),
        );
        write(work, KEY, &root("Secret", "La llave", &knowing(&values)))
    })
}

fn told(open: &Open) -> Result<Discoveries, Box<dyn Error>> {
    Ok(open.engine.discoveries(WORK)?)
}

fn moments(found: &Discoveries) -> Vec<(MomentWhen, Vec<String>, Option<String>)> {
    found
        .moments
        .iter()
        .map(|one| {
            let part = one.at.map(|at| found.parts[at as usize].id.clone());
            (one.when, one.who.clone(), part)
        })
        .collect()
}

fn named(who: &[&str]) -> Vec<String> {
    who.iter().map(|one| (*one).to_owned()).collect()
}

fn file(open: &Open) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(open.work.join(KEY))?)
}

fn place(who: &str, part: Option<String>) -> DiscoveryChange {
    DiscoveryChange::Place {
        who: who.to_owned(),
        know: Stands::Knows,
        part,
    }
}

#[test]
fn e169_e170_the_moments_fall_in_their_groups_and_choosing_where_writes_the_root() -> Test {
    let open = key_story()?;
    let found = told(&open)?;
    assert_eq!(
        found.parts[found.here.ok_or("no here")? as usize].id,
        part(3, 1)
    );
    assert_eq!(
        moments(&found),
        [
            (MomentWhen::Past, named(&["reader"]), Some(part(1, 2))),
            (MomentWhen::Now, named(&[THEO]), Some(part(3, 1))),
            (MomentWhen::Coming, named(&[THEO]), Some(part(4, 2))),
            (MomentWhen::Undecided, named(&[LENA]), None),
        ]
    );
    assert_eq!(
        found
            .people
            .iter()
            .map(|one| one.name.as_str())
            .collect::<Vec<_>>(),
        ["Theo", "Lena"]
    );
    let before = file(&open)?;
    let receipt = open
        .engine
        .change_discovery(WORK, KEY, &place(LENA, Some(part(4, 1))))?;
    assert!(!receipt.written);
    let found = told(&open)?;
    assert_eq!(
        moments(&found)[2],
        (MomentWhen::Coming, named(&[LENA]), Some(part(4, 1)))
    );
    assert!(file(&open)?.contains(&format!("in: {}", href(4, 1))));
    open.engine.undo_addition(WORK, &receipt.undo)?;
    assert_eq!(file(&open)?, before);
    Ok(())
}

#[test]
fn a_part_already_written_takes_it_as_happened_with_no_sentence_yet() -> Test {
    let open = key_story()?;
    let receipt = open
        .engine
        .change_discovery(WORK, KEY, &place(LENA, Some(part(1, 1))))?;
    assert!(receipt.written);
    let found = told(&open)?;
    let lena = found.secrets[0]
        .claims
        .iter()
        .find(|claim| claim.who == LENA)
        .ok_or("no Lena")?;
    assert_eq!(
        (lena.know, lena.since, &lena.sentence),
        (Some(Stands::Knows), Some(0), &None)
    );
    Ok(())
}

#[test]
fn e172_marking_a_sentence_moves_what_was_planned_and_suspecting_keeps_it() -> Test {
    let open = key_story()?;
    let reached = |know| DiscoveryChange::Reached {
        who: THEO.to_owned(),
        know,
        part: part(3, 1),
        quote: Some("Una tarde tranquila.".to_owned()),
        property: NAME.to_owned(),
    };
    open.engine
        .change_discovery(WORK, KEY, &reached(Stands::Suspects))?;
    assert!(
        told(&open)?.secrets[0]
            .claims
            .iter()
            .any(|c| c.who == THEO && c.planned.is_some())
    );
    let receipt = open
        .engine
        .change_discovery(WORK, KEY, &reached(Stands::Knows))?;
    assert_eq!(receipt.was_planned.as_deref(), Some("4 (II)"));
    let found = told(&open)?;
    let theo: Vec<_> = found.secrets[0]
        .claims
        .iter()
        .filter(|c| c.who == THEO)
        .collect();
    assert!(theo.iter().all(|claim| claim.planned.is_none()));
    assert!(
        theo.iter()
            .any(|claim| claim.sentence.as_deref() == Some("Una tarde tranquila."))
    );
    Ok(())
}

/// What Theo still has to find out.
fn waiting_theo(found: &Discoveries) -> Result<&DiscoveryMoment, Box<dyn Error>> {
    let theirs = |one: &&DiscoveryMoment| one.pending && one.who == named(&[THEO]);
    Ok(found.moments.iter().find(theirs).ok_or("none")?)
}

#[test]
fn e173_a_moved_part_takes_its_moment_and_a_deleted_one_says_where_it_was() -> Test {
    let open = key_story()?;
    open.engine
        .move_branch(WORK, &part(4, 2), &BranchMove::Up)?;
    let found = told(&open)?;
    let theo = waiting_theo(&found)?;
    let at = theo.at.ok_or("not placed")? as usize;
    assert_eq!(found.parts[at].label, "4 (I)");
    let now = found.parts[at].id.clone();
    open.engine.delete_branch(WORK, &now)?;
    let found = told(&open)?;
    let theo = waiting_theo(&found)?;
    assert_eq!(
        (theo.when, theo.was.as_deref()),
        (MomentWhen::Undecided, Some("4 (I)"))
    );
    assert!(file(&open)?.contains("was: 4 (I)"));
    Ok(())
}

/// Gives a root another name from its page, which shows it at `revision`.
fn name_it(open: &Open, root: &str, revision: &str) -> Result<(), EngineError> {
    let changes = RootEdits {
        aliases: vec!["Otra".to_owned()],
        ..RootEdits::default()
    };
    open.engine
        .save_root(WORK, root, revision, changes)
        .map(drop)
}

#[test]
fn the_root_on_its_page_can_still_be_saved_after_a_part_is_deleted() -> Test {
    let open = key_story()?;
    let lena = open.engine.open_root(WORK, LENA)?.revision;
    open.engine.delete_branch(WORK, &part(4, 2))?;
    name_it(&open, LENA, &lena)?;
    Ok(())
}

/// The page of a root that named the part shows what it said before: what the deletion wrote there stays, and hers goes in with it.
#[test]
fn the_root_that_named_a_deleted_part_is_saved_with_what_the_deletion_wrote() -> Test {
    let open = key_story()?;
    let key = open.engine.open_root(WORK, KEY)?.revision;
    open.engine.delete_branch(WORK, &part(3, 1))?;
    let after = file(&open)?;
    assert_ne!(store::hash(after.as_bytes()), key);
    name_it(&open, KEY, &key)?;
    let saved = file(&open)?;
    assert!(saved.contains("Otra") && !after.contains("Otra"));
    let kept = |line: &&str| !line.contains("Otra") && !line.contains("aliases");
    let lost: Vec<&str> = after
        .lines()
        .filter(kept)
        .filter(|line| !saved.contains(line))
        .collect();
    assert!(lost.is_empty(), "{lost:?}");
    Ok(())
}

#[test]
fn e173_publishing_with_something_planned_is_asked_until_answered() -> Test {
    let open = key_story()?;
    open.engine
        .change_discovery(WORK, KEY, &place(LENA, Some(part(4, 1))))?;
    let published =
        fs::read_to_string(open.work.join(part(4, 1)))?.replace("status: draft", "status: stable");
    fs::write(open.work.join(part(4, 1)), published)?;
    let found = told(&open)?;
    let look = found
        .looks
        .iter()
        .find(|one| one.kind == LookKind::Published)
        .ok_or("not asked")?;
    assert_eq!(look.who.as_deref(), Some(LENA));
    let yes = DiscoveryChange::Reached {
        who: LENA.to_owned(),
        know: Stands::Knows,
        part: part(4, 1),
        quote: None,
        property: NAME.to_owned(),
    };
    open.engine.change_discovery(WORK, KEY, &yes)?;
    assert!(told(&open)?.looks.is_empty());
    Ok(())
}

#[test]
fn e174_knowing_before_suspecting_is_looked_at_and_leaves_when_corrected() -> Test {
    let open = key_story()?;
    let suspects = |to| DiscoveryChange::Place {
        who: LENA.to_owned(),
        know: Stands::Suspects,
        part: Some(to),
    };
    open.engine
        .change_discovery(WORK, KEY, &place(LENA, Some(part(4, 1))))?;
    open.engine
        .change_discovery(WORK, KEY, &suspects(part(4, 2)))?;
    let found = told(&open)?;
    assert_eq!(
        found.looks.iter().map(|one| one.kind).collect::<Vec<_>>(),
        [LookKind::KnowsFirst]
    );
    open.engine
        .change_discovery(WORK, KEY, &suspects(part(3, 2)))?;
    assert!(told(&open)?.looks.is_empty());
    Ok(())
}

#[test]
fn e142_who_knows_on_any_root_under_any_name() -> Test {
    let open = open(|work| {
        story(work, &[])?;
        let values = format!(
            "      - {{ who: reader, value: not-yet, planned: {{ value: suspects, in: {} }} }}\n",
            href(4, 1)
        );
        let text = root("Object", "El bolso", &knowing(&values)).replace(NAME, "Quién lo ha visto");
        write(work, "roots/objects/bag.md", &text)
    })?;
    let found = told(&open)?;
    assert_eq!(found.moments.len(), 1);
    assert_eq!(found.moments[0].know, Stands::Suspects);
    let change = place("reader", Some(part(4, 2)));
    open.engine
        .change_discovery(WORK, "roots/objects/bag.md", &change)?;
    let text = fs::read_to_string(open.work.join("roots/objects/bag.md"))?;
    assert!(text.contains("Quién lo ha visto") && text.contains(&href(4, 2)));
    Ok(())
}

#[test]
fn a_poem_whose_lines_end_in_two_spaces_is_a_part_where_it_appears() -> Test {
    let open = key_story()?;
    becomes_verse(&open.engine, WORK, "part")?;
    let poem = branch("part", 2, "stable", "La llave  \nsigue en el cajón.");
    write(&open.work, &part(2, 2), &poem)?;
    assert_eq!(told(&open)?.secrets[0].unnamed, None);
    Ok(())
}

#[test]
fn not_appearing_since_a_whole_episode_went_by() -> Test {
    let open = key_story()?;
    let found = told(&open)?;
    let unnamed = found.secrets[0]
        .unnamed
        .map(|at| found.parts[at as usize].label.clone());
    assert_eq!(unnamed.as_deref(), Some("1 (II)"));
    Ok(())
}

fn guide() -> Result<Open, Box<dyn Error>> {
    open(|work| {
        story(
            work,
            &[
                ((1, 2), "Sin el hilván la tela baila."),
                ((2, 1), "El remate cierra la puntada."),
            ],
        )?;
        write(
            work,
            "species.md",
            "---\ntype: Species\ntitle: Libre\nx-vivarium-species: free\n---\n",
        )?;
        let at = |values: &str| knowing(values);
        let basting = at(&format!(
            "      - {{ who: reader, value: knows, since: {} }}\n",
            href(3, 1)
        ));
        write(
            work,
            "roots/concepts/basting.md",
            &root("Root", "Hilván", &basting),
        )?;
        let knot = at("      - { who: reader, value: not-yet }\n");
        write(
            work,
            "roots/concepts/knot.md",
            &root("Root", "Remate", &knot),
        )
    })
}

#[test]
fn e159_e160_a_guide_says_what_is_learnt_and_what_is_named_before_it_is_explained() -> Test {
    let open = guide()?;
    let found = told(&open)?;
    assert!(found.reader_only && found.people.is_empty());
    assert_eq!(
        moments(&found),
        [
            (MomentWhen::Now, named(&["reader"]), Some(part(3, 1))),
            (MomentWhen::Undecided, named(&["reader"]), None),
        ]
    );
    let look = found.looks.first().ok_or("nothing to look at")?;
    assert_eq!(look.kind, LookKind::NamedFirst);
    assert_eq!(found.parts[look.at as usize].id, part(1, 2));
    open.engine.set_metrics_aside(
        WORK,
        AsideChange::Question {
            key: look.key.clone(),
            fact: look.fact.clone(),
        },
    )?;
    assert!(told(&open)?.looks.is_empty());
    Ok(())
}

#[test]
fn e171_the_assistants_read_what_is_found_out_in_a_part_and_nothing_of_a_root_kept_from_them()
-> Test {
    let open = key_story()?;
    let believing = fs::read_to_string(open.work.join(KEY))?.replace(
        "- { who: ../characters/lena.md, value: not-yet }",
        &format!(
            "- {{ who: ../characters/lena.md, value: not-yet, planned: {{ value: knows, in: {} }} }}",
            href(3, 1)
        ),
    );
    fs::write(open.work.join(KEY), believing)?;
    let server = lock(&open.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let ask = || {
        let arguments = serde_json::json!({ "branch": part(3, 1) });
        text(&server.try_tool(
            "read_knowledge",
            arguments.as_object().cloned().unwrap_or_default(),
        ))
    };
    let said = ask();
    assert!(
        said.contains("\"plannedHere\":\"knows\"") && said.contains("Lena"),
        "{said}"
    );
    let kept = root("Character", "Lena", "x-vivarium-context: never\n");
    fs::write(open.work.join(LENA), kept)?;
    let said = ask();
    assert!(!said.contains("Lena") && said.contains("Theo"), "{said}");
    Ok(())
}

#[test]
fn e172_what_a_close_proposes_counts_only_when_accepted_and_never_names_a_hidden_root() -> Test {
    let open = key_story()?;
    let work = Directory::open(&open.work)?;
    let kit = open.engine.work_kit(&open.work).into_owned();
    let branch = part(2, 2);
    let written = fs::read_to_string(open.work.join(&branch))?;
    fs::write(
        open.work.join(&branch),
        format!("{written}Theo vio la llave.\n"),
    )?;
    let before = fs::read_to_string(open.work.join(KEY))?;
    let asked = |who: &str| DiscoveryProposal {
        root: "La llave".to_owned(),
        who: who.to_owned(),
        knows: true,
        quote: "Theo vio la llave.".to_owned(),
    };
    let mut store = Store::default();
    let mut record = Record::read(&work, &branch)?;
    record.propose_discovery(&mut store, &work, &kit, &asked("Theo"))?;
    assert_eq!(fs::read_to_string(open.work.join(KEY))?, before);
    let kept = root("Character", "Lena", "x-vivarium-context: never\n");
    fs::write(open.work.join(LENA), kept)?;
    assert!(
        record
            .propose_discovery(&mut store, &work, &kit, &asked("Lena"))
            .is_err()
    );
    Ok(())
}

/// Accepts that Theo knows of the key in the closing part, and gives what its root then holds.
fn theo_finds_out(open: &Open, branch: &str) -> Result<String, Box<dyn Error>> {
    let work = Directory::open(&open.work)?;
    let kit = open.engine.work_kit(&open.work).into_owned();
    let asked = DiscoveryProposal {
        root: "La llave".to_owned(),
        who: "Theo".to_owned(),
        knows: true,
        quote: "Theo vio la llave.".to_owned(),
    };
    let mut store = Store::default();
    let mut record = Record::read(&work, branch)?;
    let id = record.propose_discovery(&mut store, &work, &kit, &asked)?;
    let choice = CloseDecision::Accept { edited: None };
    let at = "2026-12-23T23:29:00Z".to_owned();
    record.decide(&mut store, &work, branch, &id, choice, at)?;
    Ok(fs::read_to_string(open.work.join(KEY))?)
}

/// The roots turn to the new format one by one, when she saves them: a close does not wait for that.
#[test]
fn e172_a_close_proposes_on_a_root_not_saved_yet_in_the_new_format() -> Test {
    let open = key_story()?;
    let branch = part(2, 2);
    let written = fs::read_to_string(open.work.join(&branch))?;
    let text = format!("{written}Theo vio la llave.\n");
    fs::write(open.work.join(&branch), text)?;
    let old = format!(
        "x-vivarium-known-by:\n  - who: ../characters/lena.md\n    since: {}\n",
        href(1, 1)
    );
    fs::write(open.work.join(KEY), root("Secret", "La llave", &old))?;
    let text = theo_finds_out(&open, &branch)?;
    for wanted in ["x-vivarium-properties:", "lena.md", "theo.md"] {
        assert!(text.contains(wanted), "{text}");
    }
    Ok(())
}

#[test]
fn e172_accepting_a_proposal_writes_what_the_author_left_in_it() -> Test {
    let open = key_story()?;
    let work = Directory::open(&open.work)?;
    let kit = open.engine.work_kit(&open.work).into_owned();
    let branch = part(2, 2);
    let written = fs::read_to_string(open.work.join(&branch))?;
    fs::write(
        open.work.join(&branch),
        format!("{written}Theo vio la llave.\n"),
    )?;
    let asked = DiscoveryProposal {
        root: "La llave".to_owned(),
        who: "Theo".to_owned(),
        knows: true,
        quote: "Theo vio la llave.".to_owned(),
    };
    let mut store = Store::default();
    let mut record = Record::read(&work, &branch)?;
    let id = record.propose_discovery(&mut store, &work, &kit, &asked)?;
    let left =
        serde_json::json!({ "who": LENA, "knows": false, "part": part(4, 1), "later": true });
    let choice = CloseDecision::Accept {
        edited: Some(left.to_string()),
    };
    let at = "2026-12-23T23:29:00Z".to_owned();
    record.decide(&mut store, &work, &branch, &id, choice, at)?;
    let text = fs::read_to_string(open.work.join(KEY))?;
    let planned = format!("planned: {{ value: suspects, in: {} }}", href(4, 1));
    assert!(text.contains(&planned), "{text}");
    assert!(!text.contains("Theo vio la llave."), "{text}");
    Ok(())
}

#[test]
fn e160_in_a_guide_each_thing_says_where_it_is_named_explained_and_used() -> Test {
    let open = key_story()?;
    fs::write(
        open.work.join("species.md"),
        "---\ntype: Species\nx-vivarium-species: free\n---\n",
    )?;
    fs::write(
        open.work.join(KEY),
        root(
            "Root",
            "La llave",
            &format!(
                "x-vivarium-properties:\n  - name: Quién lo sabe\n    holds: who-knows\n    values:\n      - {{ who: reader, value: knows, since: {} }}\n",
                href(2, 2)
            ),
        ),
    )?;
    let path = open.work.join(part(3, 1));
    let text = fs::read_to_string(&path)?;
    fs::write(&path, format!("{text}\nQuita la llave ya. Sobra.\n"))?;
    let found = told(&open)?;
    let thread = found.secrets.first().ok_or("none")?;
    let kinds: Vec<_> = thread.trail.iter().map(|one| one.kind).collect();
    assert_eq!(
        kinds,
        [TraceKind::Named, TraceKind::Explained, TraceKind::Used]
    );
    assert_eq!(thread.trail[0].sentence, "La llave quedó en el cajón.");
    assert_eq!(thread.trail[2].sentence, "Quita la llave ya.");
    Ok(())
}
