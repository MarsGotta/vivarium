//! What every kind of run hands an assistant, on a large invented work, asked the way an assistant asks: no
//! answer is longer than a page, every page of a long one arrives and joins into the answer, nothing
//! counts as read before its last page, and no answer names a file of the Mac.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use rmcp::model::JsonObject;
use serde_json::{Value, json};

use crate::base::locks::lock;
use crate::material::api::tests::canon_of;
use crate::notebook::api::tests::decisions;
use crate::team::api::tests::tool_server::{Run, Test, WORK, started, text};
use crate::team::tools::{self, MadeRun as Made, Vivarium};
use crate::writing::comments::Comment;

/// The longest a page is, and the lines that say which page it is.
const PAGE: usize = 20_000;
const AROUND: usize = 300;
/// The part every run is about: the longest of the fifty.
const LONG: &str = "branches/ep4-mareas/ch-01/part-01.md";

type Large = Result<Run, Box<dyn std::error::Error>>;

fn put(root: &Path, relative: &str, text: &str) -> Test {
    let file = root.join(relative);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(file, text)?;
    Ok(())
}

fn front(level: &str, order: usize, status: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: {level}\nstatus: {status}\nx-vivarium-order: {order}\n---\n"
    )
}

/// The names of the eighty roots, each linked to the two after it.
fn root(at: usize) -> (&'static str, &'static str, String) {
    let (folder, kind, name) = match at % 4 {
        0 | 1 => ("characters", "Character", "Nora"),
        2 => ("objects", "Object", "Campana"),
        _ => ("places", "Place", "Muelle"),
    };
    (folder, kind, format!("{name} {at}"))
}

fn slug(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

fn roots(work: &Path) -> Test {
    for at in 0..80 {
        let (folder, kind, name) = root(at);
        let mut body = format!("{name} guarda la marea en el puerto.\n\n");
        for other in [(at + 1) % 80, (at + 2) % 80] {
            let (folder, _, name) = root(other);
            let _ = writeln!(body, "Conoce a [{name}](../{folder}/{}.md).", slug(&name));
        }
        body.push_str(&"El faro seguía apagado sobre la marea.\n".repeat(20));
        put(
            work,
            &format!("roots/{folder}/{}.md", slug(&name)),
            &format!("---\ntype: {kind}\ntitle: {name}\n---\n\n{body}"),
        )?;
    }
    Ok(())
}

/// A part that names many of the roots, with three scenes.
fn prose(part: usize, paragraphs: usize) -> String {
    let scene = |from: usize| {
        (from..from + paragraphs).fold(String::new(), |mut all, at| {
            let (_, _, one) = root((part + at) % 80);
            let (_, _, other) = root((part + at + 7) % 80);
            let _ = write!(
                all,
                "{one} miró el mar junto a {other} mientras la campana daba las diez en Tidewater, parte {part}, línea {at}.\n\n"
            );
            all
        })
    };
    format!("\n{}* * *\n\n{}* * *\n\n{}", scene(0), scene(3), scene(9))
}

fn parts(work: &Path) -> Test {
    put(
        work,
        "branches/ep4-mareas/branch.md",
        &format!("{}\nMareas.\n", front("episode", 4, "draft")),
    )?;
    for chapter in 1..=5 {
        let folder = format!("branches/ep4-mareas/ch-{chapter:02}");
        put(
            work,
            &format!("{folder}/branch.md"),
            &format!("{}\nPlan.\n", front("chapter", chapter, "draft")),
        )?;
        for part in 1..=10 {
            let number = (chapter - 1) * 10 + part;
            let length = if number == 1 { 120 } else { 6 };
            let status = if number < 40 { "stable" } else { "draft" };
            put(
                work,
                &format!("{folder}/part-{number:02}.md"),
                &format!("{}{}", front("part", part, status), prose(number, length)),
            )?;
        }
    }
    Ok(())
}

fn documents(work: &Path) -> Test {
    let long = |line: &str| format!("{line}\n\n").repeat(400);
    for (file, kind, line) in [
        (
            "tone.md",
            "Tone",
            "Seco y marinero, con la marea siempre cerca.",
        ),
        (
            "zeed.md",
            "Zeed",
            "**Nora** vuelve a una ciudad de mareas que no la espera.",
        ),
        (
            "outline.md",
            "Outline",
            "El faro se apaga y nadie sabe quién tiene la llave.",
        ),
        (
            "where-we-are.md",
            "State",
            "La marea sube y el faro sigue apagado.",
        ),
    ] {
        put(
            work,
            file,
            &format!("---\ntype: {kind}\n---\n\n{}", long(line)),
        )?;
    }
    for at in 0..30 {
        put(
            work,
            &format!("roots/decisions/decision-{at}.md"),
            &decisions::decision(&["Iris esperaba con Nora"], "decidida"),
        )?;
    }
    Ok(())
}

/// The memories, a skill, her notes and the folder a bring-in would read.
fn extras(space: &Path) -> Test {
    let long = "Nora nunca habla de la marea delante de Theo.\n".repeat(600);
    put(
        space,
        ".vivarium/agent/memory.md",
        "- [Marea](memory/marea.md)\n",
    )?;
    put(
        space,
        ".vivarium/agent/memory/marea.md",
        &format!("---\ntitle: Marea\ntype: agreement\nstatus: current\n---\n\n{long}"),
    )?;
    put(
        space,
        "skills/oficio/SKILL.md",
        &format!("---\nname: oficio\ndescription: Cómo se cuenta aquí.\n---\n\n{long}"),
    )?;
    put(space, "AGENTS.md", &long)?;
    put(space, &format!("{WORK}/bible/notas.md"), &long)
}

fn large() -> Large {
    let run = started()?;
    let work = run.space.path().join(WORK);
    roots(&work)?;
    parts(&work)?;
    documents(&work)?;
    extras(run.space.path())?;
    run.open_work()?;
    let transcript = (0..900).fold(String::from("<h1>Episodio 1</h1>"), |mut all, at| {
        let _ = write!(
            all,
            "<p>NORA: La marea de la noche {at} traía la llave.</p>"
        );
        all
    });
    canon_of(&run.engine, WORK, "mareas.html", &transcript)?;
    Ok(run)
}

fn comment() -> Result<Comment, serde_json::Error> {
    serde_json::from_value(json!({
        "id": "c1", "author": "author", "label": "continuidad", "root": "roots/objects/campana-2.md",
        "quote": "la campana", "prefix": "", "suffix": "", "rationale": "Ya lo sabe. ".repeat(3_000),
        "proposal": null, "status": "open", "reason": null, "createdAt": "2026-12-09T12:00:00Z"
    }))
}

fn servers(run: &Run) -> Result<Vec<(&'static str, Vivarium)>, Box<dyn std::error::Error>> {
    let base = run.tools().ok_or("no tools")?;
    let comment = comment()?;
    tools::every_run(Made {
        base: &base,
        branch: LONG,
        comment: &comment,
        files: vec![("bible/notas.md".to_owned(), "unrecognized")],
        document: "**Nora.** La marea.\n\nUn párrafo sin marca sobre la marea.\n\n".repeat(600),
    })
    .ok_or_else(|| "a run has no server".into())
}

/// The reads of the runs that have the whole work to look at, and those of what she is remembered for.
const READS: &str = "list_branches read_branch read_where_we_are read_story_state list_roots read_root query_graph \
    search_work read_voice read_work_document read_knowledge read_decisions read_notebook read_craft_metrics \
    read_timeline read_tree read_discoveries read_comments read_marks list_scenes read_scene read_style \
    read_preferences search_canon read_canon read_scene_checks read_task_context read_character_functions \
    read_setups list_skills read_skill";
const MEMORY: &str = "read_memory search_memory search_conversations";
const CHAT: &str = "propose_document propose_prose propose_decision open_in_app propose_in_app propose_memory \
    propose_skill";

/// The tools each kind of run offers, before the one that goes on with a long answer.
const OFFERED: [(&str, &[&str]); 14] = [
    ("chat", &[READS, MEMORY, CHAT]),
    ("prepare", &[READS, MEMORY, CHAT, "read_author_notes"]),
    ("draft", &[READS, MEMORY, "propose_draft"]),
    ("review", &[READS, MEMORY, "begin_lens propose_comment"]),
    (
        "consistency",
        &[READS, MEMORY, "begin_lens propose_comment"],
    ),
    (
        "discussion",
        &[READS, MEMORY, "read_thread reply_to_comment"],
    ),
    (
        "close",
        &[
            READS,
            MEMORY,
            "propose_change propose_decision propose_voice propose_plan propose_function propose_discovery",
            "read_practice_guide propose_practice_entry withdraw_proposal",
        ],
    ),
    ("propagation", &[READS, "propose_change withdraw_proposal"]),
    (
        "canon",
        &["list_roots read_root search_canon read_canon propose_attribution"],
    ),
    (
        "migration",
        &["list_legacy_files read_legacy_file propose_group"],
    ),
    (
        "presence",
        &["list_scenes read_scene read_branch list_roots propose_presence"],
    ),
    ("lessons", &["read_rejections propose_preference"]),
    ("marks", &["read_paragraphs propose_marks"]),
    ("example", &["read_paragraphs propose_example"]),
];

#[test]
fn each_kind_of_run_offers_these_tools_and_no_other() -> Test {
    let run = started()?;
    run.open_work()?;
    let offered: Vec<(&str, String)> = servers(&run)?
        .iter()
        .map(|(kind, server)| {
            let names: Vec<String> = server.offered().into_iter().map(|(name, _)| name).collect();
            (*kind, names.join(" "))
        })
        .collect();
    let expected: Vec<(&str, String)> = OFFERED
        .iter()
        .map(|(kind, parts)| (*kind, format!("{} read_more", parts.join(" "))))
        .collect();
    assert_eq!(offered, expected);
    Ok(())
}

/// What each read is asked with. A read that is not here is asked with nothing.
fn asked(tool: &str, canon: &str) -> Vec<Value> {
    let nora = "roots/characters/nora-0.md";
    let mut asked = vec![
        ("read_branch", json!({ "branch": LONG })),
        ("read_root", json!({ "root": nora })),
        ("read_work_document", json!({})),
        ("read_work_document", json!({ "document": "outline" })),
        ("read_knowledge", json!({ "branch": LONG })),
        ("read_knowledge", json!({ "root": nora })),
        ("read_craft_metrics", json!({ "branch": LONG })),
        ("read_scene", json!({ "branch": LONG, "index": 0 })),
        ("read_style", json!({})),
        ("read_style", json!({ "branch": LONG })),
        ("search_canon", json!({ "words": "marea" })),
        ("search_work", json!({ "words": "marea" })),
        (
            "search_work",
            json!({ "words": "marea", "in": "roots", "limit": 30 }),
        ),
        ("query_graph", json!({})),
        ("query_graph", json!({ "root": nora })),
        ("read_canon", json!({})),
        ("read_canon", json!({ "document": canon })),
        ("read_skill", json!({ "name": "oficio" })),
        ("read_memory", json!({ "slug": "marea", "layer": "space" })),
        ("search_memory", json!({ "query": "marea" })),
        ("search_conversations", json!({ "query": "marea" })),
        ("read_legacy_file", json!({ "path": "bible/notas.md" })),
    ];
    asked.extend(
        ["write", "review", "plan", "close", "chat"]
            .map(|task| ("read_task_context", json!({ "task": task, "branch": LONG }))),
    );
    let mine: Vec<Value> = asked
        .into_iter()
        .filter(|(name, _)| *name == tool)
        .map(|(_, arguments)| arguments)
        .collect();
    if mine.is_empty() {
        vec![json!({})]
    } else {
        mine
    }
}

fn object(value: &Value) -> JsonObject {
    value.as_object().cloned().unwrap_or_default()
}

/// The page's own text, without the lines that say which page it is, and the answer's name when
/// there is more.
fn page_of(said: &str) -> (String, Option<String>) {
    let Some(rest) = said.strip_prefix("[Answer ") else {
        return (said.to_owned(), None);
    };
    let name = rest.split(',').next().map(str::to_owned);
    let body = rest.split_once("]\n\n").map_or("", |(_, body)| body);
    let more = body.rsplit_once("\n\n[Page ");
    match more {
        Some((text, end)) if end.contains("Go on with read_more") => (text.to_owned(), name),
        _ => (body.to_owned(), None),
    }
}

/// No file of the Mac, wherever it is, is named in what an assistant is handed.
fn names_no_file_of_the_mac(said: &str, space: &Path, what: &str) {
    for outside in [
        space.to_string_lossy().as_ref(),
        "/Users/",
        "/private/",
        "/var/folders/",
    ] {
        assert!(!said.contains(outside), "{what} names {outside}");
    }
}

/// Makes one read as an assistant does, to its last page. Says how many pages it had.
fn read_whole(server: &Vivarium, tool: &str, arguments: &Value, space: &Path, what: &str) -> usize {
    let whole = text(&server.apart().try_tool(tool, object(arguments)));
    let known = server.handed_whole(tool);
    let told = server.told_as_read();
    let (result, _) = server.call_as_agent(tool, object(arguments));
    assert_ne!(result.is_error, Some(true), "{what}: {}", text(&result));
    let mut said = text(&result);
    let mut joined = String::new();
    let mut pages = 1;
    loop {
        assert!(
            said.chars().count() <= PAGE + AROUND,
            "{what}: page {pages} is too long"
        );
        names_no_file_of_the_mac(&said, space, what);
        let (page, more) = page_of(&said);
        joined.push_str(&page);
        let Some(answer) = more else { break };
        if !known {
            assert!(
                !server.handed_whole(tool),
                "{what}: read before page {pages}"
            );
        }
        assert!(
            server
                .told_as_read()
                .iter()
                .all(|label| told.contains(label) || label.contains('(')),
            "{what}: the author is told of a read that is not done"
        );
        pages += 1;
        let next = json!({ "answer": answer, "page": pages });
        let (result, _) = server.call_as_agent("read_more", object(&next));
        assert_ne!(result.is_error, Some(true), "{what}: page {pages} was lost");
        said = text(&result);
    }
    assert_eq!(joined, whole, "{what}: the pages are not the answer");
    assert!(
        server.handed_whole(tool),
        "{what}: read to the end and not noted"
    );
    pages
}

/// The end of a long part is on its last page: a review that stops at the first has not read it.
#[test]
fn a_review_of_a_long_part_has_read_it_only_with_its_last_page() -> Test {
    let run = large()?;
    let review = run.tools().ok_or("no tools")?.reviewing(LONG);
    let review = review.ok_or("no review")?;
    let asked = json!({ "branch": LONG });
    let (mut answer, _) = review.call_as_agent("read_branch", object(&asked));
    let mut page = 1;
    while let (_, Some(name)) = page_of(&text(&answer)) {
        assert!(!review.may_comment_on(LONG), "page {page} is not all of it");
        page += 1;
        let next = json!({ "answer": name, "page": page });
        (answer, _) = review.call_as_agent("read_more", object(&next));
    }
    assert!(page > 1, "the part is long enough to be paged");
    assert!(review.may_comment_on(LONG));
    Ok(())
}

/// Every read one kind of run offers, each to its last page. Says which tools paged and how many
/// reads were made.
fn reads_of(kind: &str, server: &Vivarium, canon: &str, space: &Path) -> (Vec<String>, usize) {
    let mut paged = Vec::new();
    let mut reads = 0;
    for (tool, only_reads) in server.offered() {
        if !only_reads || tool == "read_more" {
            continue;
        }
        for arguments in asked(&tool, canon) {
            let what = format!("{kind}: {tool} {arguments}");
            reads += 1;
            if read_whole(server, &tool, &arguments, space, &what) > 1 {
                paged.push(tool.clone());
            }
        }
    }
    (paged, reads)
}

#[test]
fn every_read_of_every_kind_of_run_arrives_whole_in_pages() -> Test {
    let run = large()?;
    let canon = run
        .engine
        .canon_documents(WORK)?
        .first()
        .ok_or("no canon")?
        .id
        .clone();
    let space = run.space.path().canonicalize()?;
    let servers = servers(&run)?;
    // One thread for each kind of run: each has its own server, and the work is large.
    let done = std::thread::scope(|scope| {
        let runs: Vec<_> = servers
            .iter()
            .map(|(kind, server)| scope.spawn(|| reads_of(kind, server, &canon, &space)))
            .collect();
        runs.into_iter()
            .map(|run| run.join())
            .collect::<Result<Vec<_>, _>>()
    })
    .map_err(|_| "a kind of run failed, as told above")?;
    let reads: usize = done.iter().map(|(_, reads)| reads).sum();
    let paged: std::collections::BTreeSet<String> =
        done.into_iter().flat_map(|(paged, _)| paged).collect();
    // The work is large enough for the paging to have been tried where it matters.
    for tool in [
        "read_branch",
        "read_work_document",
        "read_memory",
        "read_legacy_file",
        "read_thread",
        "read_practice_guide",
        "read_rejections",
    ] {
        assert!(paged.contains(tool), "{tool} never paged: {paged:?}");
    }
    assert!(reads > 150, "only {reads} reads");
    drop(lock(&run.engine.server).vivarium.take());
    Ok(())
}
