//! The story tools, asked through the real MCP server on a real author space: what each one answers,
//! how much of it, and what it leaves out.

use std::fs;

use serde_json::{Value, json};

use std::path::Path;
use std::time::{Duration, SystemTime};

use vivarium_core::{Gap, Passage, add_gap, new_file};

use super::lock;
use super::tool_server_tests::{
    CHAPTER, EPISODE, FileSnapshot, PART_1, PART_2, Run, Test, WORK, files, started, text,
};
use crate::kit::VoiceKind;
use crate::store::Store;

const KNOWN: &str = "roots/secrets/cartas.md";

fn write(run: &Run, relative: &str, source: &str) -> Test {
    let path = run.space.path().join(WORK).join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, source)?;
    Ok(())
}

/// A work with two characters and a secret that Nora knows since the published part and Iris since the
/// draft, a comment of each label and the tone, the Semilla and the outline.
fn story() -> Result<Run, Box<dyn std::error::Error>> {
    let run = started()?;
    for (name, folder) in [("nora", "characters"), ("iris", "characters")] {
        let title = name[..1].to_uppercase() + &name[1..];
        write(
            &run,
            &format!("roots/{folder}/{name}.md"),
            &format!("---\ntype: Character\ntitle: {title}\n---\n\n{title}.\n"),
        )?;
    }
    write(
        &run,
        KNOWN,
        &format!(
            "---\ntype: Secret\ntitle: Las cartas\nx-vivarium-known-by:\n  - who: ../characters/nora.md\n    since: ../../{PART_1}\n  - who: ../characters/iris.md\n    since: ../../{PART_2}\n---\n\nEl fajo.\n"
        ),
    )?;
    write(
        &run,
        "tone.md",
        "---\ntype: Tone\n---\n\nSeco y marinero.\n",
    )?;
    write(
        &run,
        "zeed.md",
        "---\ntype: Zeed\n---\n\nUna ciudad de mareas.\n",
    )?;
    write(
        &run,
        "outline.md",
        "---\ntype: Outline\n---\n\nEl faro se apaga.\n",
    )?;
    decided(&run)?;
    run.open_work()?;
    Ok(run)
}

/// The comments and the decisions the author took on them, as the work records them.
fn decided(run: &Run) -> Test {
    write(
        run,
        &format!(".vivarium/leaves/{PART_2}.json"),
        &json!({"comments": [
            {"id": "c1", "status": "open", "label": "voz", "quote": "Iris", "rationale": "Más seco."},
            {"id": "c2", "status": "open", "label": "continuidad", "quote": "Nora", "rationale": "Ya lo sabe."},
            {"id": "c3", "status": "accepted", "label": "voz", "quote": "faro", "rationale": "Repite."},
            {"id": "c4", "status": "rejected", "label": "voz", "quote": "agua", "rationale": "Estilo."},
        ]})
        .to_string(),
    )?;
    write(
        run,
        ".vivarium/decisions.jsonl",
        &[
            json!({"date": "2026-12-01", "branch": PART_2, "kind": "acceptComment", "commentId": "c3", "quote": "fanal", "proposal": "faro", "proposedBy": "ai", "decidedBy": "author"}),
            json!({"date": "2026-12-02", "branch": PART_2, "kind": "rejectComment", "commentId": "c4", "quote": "agua", "reason": "estilo", "decidedBy": "author"}),
        ]
        .map(|line| line.to_string())
        .join("\n"),
    )?;
    Ok(())
}

fn ask(run: &Run, name: &str, arguments: Value) -> Result<Value, Box<dyn std::error::Error>> {
    let vivarium = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let object = arguments.as_object().cloned().unwrap_or_default();
    let answer = vivarium.try_tool(name, object);
    let said = text(&answer);
    assert_ne!(answer.is_error, Some(true), "{name}: {said}");
    Ok(serde_json::from_str(&said)?)
}

fn one<'a>(list: &'a Value, key: &str, value: &str) -> &'a Value {
    list.as_array()
        .and_then(|items| items.iter().find(|item| item[key] == value))
        .unwrap_or(&Value::Null)
}

#[test]
fn the_story_state_says_where_the_story_stands() -> Test {
    let run = story()?;
    let day = Duration::from_secs(86_400);
    let old = fs::File::options()
        .write(true)
        .open(run.space.path().join(WORK).join("where-we-are.md"))?;
    old.set_modified(SystemTime::now() - 30 * day)?;
    let state = ask(&run, "read_story_state", json!({}))?;

    let tree = state["tree"].as_array().ok_or("no tree")?;
    let levels: Vec<_> = tree.iter().map(|node| node["level"].as_str()).collect();
    assert_eq!(
        levels,
        [Some("episode"), Some("chapter"), Some("part"), Some("part")]
    );
    assert_eq!(tree[2]["status"], "stable");
    assert_eq!(tree[3]["status"], "draft");
    assert!(
        tree[3]["words"].as_u64() > Some(20),
        "the draft has its words"
    );
    assert!(
        tree[3]["savedAt"]
            .as_str()
            .is_some_and(|saved| saved.len() == 10)
    );
    assert_eq!(state["currentPart"]["lastPublished"]["id"], PART_1);
    assert_eq!(state["currentPart"]["nextDraft"]["id"], PART_2);
    assert_eq!(state["currentPart"]["plan"]["branch"], EPISODE);
    assert_eq!(state["currentPart"]["plan"]["open"], true);
    assert_eq!(
        state["openComments"]["byLabel"],
        json!({"continuidad": 1, "voz": 1})
    );
    assert_eq!(state["pendingProposals"], json!({"close": 0, "chat": 0}));
    assert_eq!(state["whereWeAre"]["exists"], true);
    assert_eq!(state["whereWeAre"]["olderThanLatestPublished"], true);
    assert!(state["health"]["findings"].is_array());
    assert!(state["threads"]["plantedNotReturned"].is_array());
    Ok(())
}

#[test]
fn the_story_state_names_a_capped_tree_and_counts_the_rest() -> Test {
    let run = started()?;
    for number in 3..160 {
        write(
            &run,
            &format!("branches/ep3-harvest-festival/ch-05-iris/part-{number}.md"),
            &format!(
                "---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: {number}\n---\n\nUna.\n"
            ),
        )?;
    }
    run.open_work()?;
    let state = ask(&run, "read_story_state", json!({}))?;
    assert_eq!(state["tree"].as_array().map(Vec::len), Some(150));
    assert_eq!(state["treeTruncated"], true);
    Ok(())
}

#[test]
fn the_voice_comes_with_its_examples_evidence_and_practice() -> Test {
    let run = story()?;
    let space = run.space.path();
    let mut store = Store::default();
    let kind = VoiceKind {
        id: "narrative".to_owned(),
        name: "Ficción por entregas".to_owned(),
    };
    crate::voice::mark(&mut store, space, &kind, &passage())?;
    let gap = add_gap(&new_file("distance", &kind.name), &gap());
    fs::create_dir_all(space.join("voice/distance"))?;
    fs::write(space.join("voice/distance/narrative.md"), gap)?;
    fs::create_dir_all(space.join("practice"))?;
    fs::write(
        space.join("practice/narrative-guide.md"),
        "# Guía\n\n## Ahora\n\nCortar los adverbios.\n",
    )?;
    crate::voice::polish(space, &mut store, Some(true))?;
    let voice = ask(&run, "read_voice", json!({}))?;

    assert_eq!(voice["polish"], true);
    let marked = &voice["ideal"]["passages"][0];
    assert_eq!(marked["text"], "La marea no pidió permiso.");
    assert_eq!(marked["work"], "Tidewater");
    assert_eq!(marked["place"], "Ep. 3 · Cap. 5");
    let distance = &voice["distance"][0];
    assert_eq!(distance["title"], "Explicar después del gesto");
    assert_eq!(distance["quote"], "con las manos hundidas, y Nora contaba");
    assert_eq!(distance["place"], "Ep. 3 · Cap. 5");
    assert_eq!(voice["evidence"]["confirmed"][0]["becameText"], "faro");
    assert_eq!(voice["evidence"]["rejected"][0]["quote"], "agua");
    assert_eq!(voice["practiceNow"], "Cortar los adverbios.");
    Ok(())
}

fn passage() -> Passage {
    Passage {
        text: "La marea no pidió permiso.".to_owned(),
        work: "Tidewater".to_owned(),
        place: "Ep. 3 · Cap. 5".to_owned(),
        date: "2026-12-01".to_owned(),
        ..Default::default()
    }
}

fn gap() -> Gap {
    Gap {
        title: "Explicar después del gesto".to_owned(),
        text: "con las manos hundidas, y Nora contaba".to_owned(),
        cut: Some(", y Nora contaba".to_owned()),
        work: "Tidewater".to_owned(),
        place: "Ep. 3 · Cap. 5".to_owned(),
        date: "2026-12-02".to_owned(),
    }
}

#[test]
fn the_documents_are_read_whole_up_to_a_cap_and_one_at_a_time() -> Test {
    let run = story()?;
    write(
        &run,
        "tone.md",
        &format!("---\ntype: Tone\n---\n\n{}\n", "a".repeat(9_000)),
    )?;
    let all = ask(&run, "read_work_document", json!({}))?;
    assert_eq!(all["seed"]["text"], "Una ciudad de mareas.");
    assert_eq!(all["outline"]["text"], "El faro se apaga.");
    assert_eq!(all["plan"]["text"], "Guía de la rama.");
    assert_eq!(all["tone"]["truncated"], true);
    assert_eq!(all["tone"]["text"].as_str().map(str::len), Some(8_000));
    let one = ask(&run, "read_work_document", json!({"document": "outline"}))?;
    assert_eq!(one.as_object().map(serde_json::Map::len), Some(1));
    fs::remove_file(run.space.path().join(WORK).join("zeed.md"))?;
    let missing = ask(&run, "read_work_document", json!({"document": "seed"}))?;
    assert_eq!(missing["seed"]["exists"], false);
    Ok(())
}

#[test]
fn the_tone_carries_the_position_of_each_dial_it_writes() -> Test {
    let run = story()?;
    write(
        &run,
        "tone.md",
        "---\ntype: Tone\n---\n\n**Distancia (3 de 10).** Pegada a quien mira.\n\n**Humor.** Seco.\n",
    )?;
    let tone = ask(&run, "read_work_document", json!({"document": "tone"}))?;
    assert_eq!(
        tone["tone"]["dials"],
        json!([{ "name": "Distancia", "value": 3, "scale": 10, "from": "Dentro de la cabeza", "to": "Desde fuera" }]),
        "a dial with no position in the text is left out, never guessed"
    );
    let all = ask(&run, "read_work_document", json!({}))?;
    assert_eq!(all["seed"].get("dials"), None, "only the tone has dials");
    Ok(())
}

#[test]
fn knowledge_tells_a_draft_from_a_published_branch_and_refuses_both_arguments() -> Test {
    let run = story()?;
    let secret = ask(&run, "read_knowledge", json!({"root": KNOWN}))?;
    let knows = &secret["scopes"][0]["knownBy"];
    assert_eq!(one(knows, "name", "Nora")["onlyInDraft"], false);
    assert_eq!(one(knows, "name", "Iris")["onlyInDraft"], true);
    let at = ask(&run, "read_knowledge", json!({"branch": PART_2}))?;
    let iris = one(&at["roots"], "name", "Iris");
    assert_eq!(iris["atEnd"]["knows"][0]["name"], "Las cartas");
    assert_eq!(iris["atEnd"]["knows"][0]["onlyInDraft"], true);
    let both = lock(&run.engine.server).vivarium.clone().ok_or("no work")?;
    let refused = both.try_tool(
        "read_knowledge",
        json!({"root": KNOWN, "branch": PART_2})
            .as_object()
            .cloned()
            .unwrap_or_default(),
    );
    assert_eq!(refused.is_error, Some(true));
    Ok(())
}

#[test]
fn decisions_come_newest_first_and_capped() -> Test {
    let run = story()?;
    let line = |day: u32| {
        json!({"date": format!("2026-11-{day:02}"), "branch": PART_2, "kind": "rejectChatProposal", "proposalId": "p", "quote": "q", "proposed": "z", "decidedBy": "author"}).to_string()
    };
    let journal = (1..=45).map(line).collect::<Vec<_>>().join("\n");
    write(&run, ".vivarium/decisions.jsonl", &journal)?;
    let decisions = ask(&run, "read_decisions", json!({}))?;
    assert_eq!(decisions["total"], 45);
    assert_eq!(decisions["truncated"], true);
    assert_eq!(decisions["decisions"].as_array().map(Vec::len), Some(40));
    assert_eq!(decisions["decisions"][0]["date"], "2026-11-45");
    assert_eq!(decisions["decisions"][0]["decision"], "rejected");
    Ok(())
}

#[test]
fn the_craft_numbers_sit_beside_the_authors_baseline() -> Test {
    let run = started()?;
    for (number, prose) in [
        (
            3,
            "Una frase corta. Otra. Y otra más larga que las demás, con sus palabras.",
        ),
        (
            4,
            "Camina despacio por el muelle, mira el agua, y no dice nada de lo que piensa.",
        ),
    ] {
        write(
            &run,
            &format!("branches/ep3-harvest-festival/ch-05-iris/part-{number}.md"),
            &format!(
                "---\ntype: Branch\nx-vivarium-level: part\nstatus: stable\nx-vivarium-order: {number}\n---\n\n{prose}\n"
            ),
        )?;
    }
    run.open_work()?;
    let craft = ask(&run, "read_craft_metrics", json!({"branch": PART_2}))?;
    assert_eq!(craft["published"], false);
    assert_eq!(craft["baseline"]["publishedParts"], 3);
    assert!(craft["baseline"]["numbers"]["meanSentenceWords"]["mean"].as_f64() > Some(0.0));
    assert!(craft["part"]["sentences"].as_f64() > Some(3.0));
    let vivarium = lock(&run.engine.server).vivarium.clone().ok_or("no work")?;
    let refused = vivarium.try_tool(
        "read_craft_metrics",
        json!({"branch": CHAPTER})
            .as_object()
            .cloned()
            .unwrap_or_default(),
    );
    assert_eq!(
        refused.is_error,
        Some(true),
        "only the publishable level is measured"
    );
    Ok(())
}

#[test]
fn the_listings_carry_type_aliases_appearances_words_and_plan() -> Test {
    let run = story()?;
    let roots = ask(&run, "list_roots", json!({}))?;
    let nora = one(&roots["roots"], "name", "Nora");
    assert_eq!(nora["type"], "Character");
    assert_eq!(nora["firstAppearance"], "Ep. 3 · Cap. 1");
    assert!(nora["appearances"].as_u64() > Some(0));
    assert_eq!(one(&roots["roots"], "name", "Las cartas")["appearances"], 0);
    let branches = ask(&run, "list_branches", json!({}))?;
    let part = one(&branches["branches"], "id", PART_2);
    assert_eq!(part["published"], false);
    assert_eq!(part["plan"], EPISODE);
    assert!(part["words"].as_u64() > Some(20));
    assert!(part["savedAt"].is_string());
    Ok(())
}

#[test]
fn no_story_tool_changes_a_file_of_the_author() -> Test {
    let run = story()?;
    let before = authored(run.space.path())?;
    for (name, args) in [
        ("read_story_state", json!({})),
        ("read_voice", json!({})),
        ("read_work_document", json!({})),
        ("read_knowledge", json!({"branch": PART_2})),
        ("read_decisions", json!({})),
        ("read_craft_metrics", json!({"branch": PART_1})),
        ("read_timeline", json!({})),
        ("list_roots", json!({})),
        ("list_branches", json!({})),
    ] {
        ask(&run, name, args)?;
    }
    assert_eq!(authored(run.space.path())?, before);
    Ok(())
}

/// The author's own files and what the work records beside them, without the cache the engine rebuilds.
fn authored(space: &Path) -> Result<FileSnapshot, Box<dyn std::error::Error>> {
    Ok(files(space)?
        .into_iter()
        .filter(|(path, _)| {
            let name = path.to_string_lossy();
            name.ends_with(".md") || name.ends_with("decisions.jsonl") || name.contains("/leaves/")
        })
        .collect())
}

#[test]
fn the_polish_lens_is_offered_only_while_the_author_has_polish_on() -> Test {
    let run = story()?;
    write(
        &run,
        "index.md",
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n---\n",
    )?;
    let lenses = |run: &Run| -> Result<Vec<String>, Box<dyn std::error::Error>> {
        Ok(run
            .engine
            .open_work(WORK)?
            .readings
            .into_iter()
            .flat_map(|reading| reading.lenses)
            .collect())
    };
    assert!(!lenses(&run)?.contains(&"polish".to_owned()));
    let work = run.engine.work(WORK)?;
    let chosen = |run: &Run| {
        run.engine
            .select_review_lenses(&work, &["polish".to_owned()])
            .map(|found| found.len())
    };
    assert!(chosen(&run).is_err(), "a lens that is off cannot be chosen");
    crate::voice::polish(run.space.path(), &mut Store::default(), Some(true))?;
    let on = lenses(&run)?;
    let at = |id: &str| on.iter().position(|lens| lens == id);
    assert!(at("polish") > at("voice"));
    assert_eq!(chosen(&run)?, 1);
    Ok(())
}

/// The work says it is written with the long-form narrative kit, which tells story time.
fn narrative(run: &Run) -> Test {
    write(
        run,
        "index.md",
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n---\n",
    )
}

/// An event or a thread written into the work's roots.
fn story_root(run: &Run, folder: &str, kind: &str, title: &str, extra: &str) -> Test {
    let file = title.to_lowercase().replace(' ', "-");
    write(
        run,
        &format!("roots/{folder}/{file}.md"),
        &format!("---\ntype: {kind}\ntitle: {title}\n{extra}---\n\n{title}.\n"),
    )
}

/// Words the part says, after its prose.
fn say(run: &Run, branch: &str, words: &str) -> Test {
    let path = run.space.path().join(WORK).join(branch);
    let mut source = fs::read_to_string(&path)?;
    source.push_str(&format!("\n{words}\n"));
    fs::write(path, source)?;
    Ok(())
}

/// Four events, two of them told: part 1 (published) and part 2 (a draft) say them, and `read_timeline`
/// answers with them.
fn timeline_of_four_events() -> Result<Value, Box<dyn std::error::Error>> {
    let run = started()?;
    narrative(&run)?;
    for (title, extra) in [
        ("El apagon", "x-vivarium-when: día 1\n"),
        ("La regata", "x-vivarium-when: día 3\n"),
        ("El naufragio", "x-vivarium-story-order: 5\n"),
        ("El pacto", ""),
    ] {
        story_root(&run, "events", "Event", title, extra)?;
    }
    say(&run, PART_1, "Todo empezó con El apagon.")?;
    say(&run, PART_2, "Después vino La regata y El apagon.")?;
    run.open_work()?;
    ask(&run, "read_timeline", json!({}))
}

#[test]
fn the_timeline_orders_the_events_and_says_where_each_place_came_from() -> Test {
    let timeline = timeline_of_four_events()?;
    let events = &timeline["events"];
    let at = |name: &str| {
        events
            .as_array()
            .and_then(|list| list.iter().position(|event| event["name"] == name))
    };
    assert!(at("El apagon") < at("La regata"), "story time, not telling");
    for (name, from) in [
        ("El apagon", "the author's words"),
        ("El naufragio", "the author's arrangement"),
        ("El pacto", "nothing yet"),
    ] {
        assert_eq!(one(events, "name", name)["orderFrom"], from);
    }
    assert_eq!(one(events, "name", "La regata")["when"], "día 3");
    assert_eq!(
        timeline["summary"],
        json!({"placedByWords": 2, "arranged": 1, "unplaced": 1, "partsTold": 2, "draftParts": 1})
    );
    Ok(())
}

#[test]
fn the_timeline_marks_what_only_a_draft_tells() -> Test {
    let timeline = timeline_of_four_events()?;
    let events = &timeline["events"];
    let told = &one(events, "name", "El apagon")["toldIn"];
    assert_eq!(told.as_array().map(Vec::len), Some(2));
    assert_eq!(told[0]["draft"], false, "part 1 is published");
    assert_eq!(told[1]["draft"], true, "part 2 is a draft");
    assert_eq!(one(events, "name", "El apagon")["toldOnlyInDrafts"], false);
    assert_eq!(one(events, "name", "La regata")["toldOnlyInDrafts"], true);
    assert_eq!(one(events, "name", "El pacto")["toldIn"], json!([]));
    Ok(())
}

#[test]
fn the_timeline_is_capped_and_says_so() -> Test {
    let run = started()?;
    narrative(&run)?;
    for number in 0..70 {
        story_root(&run, "events", "Event", &format!("Suceso {number:02}"), "")?;
    }
    run.open_work()?;
    let timeline = ask(&run, "read_timeline", json!({}))?;
    assert_eq!(timeline["events"].as_array().map(Vec::len), Some(60));
    assert_eq!(timeline["eventsTotal"], 70);
    assert_eq!(timeline["truncated"], true);
    Ok(())
}

#[test]
fn the_story_state_lists_the_threads_the_story_left_open() -> Test {
    let run = started()?;
    narrative(&run)?;
    story_root(
        &run,
        "threads",
        "Thread",
        "El farol",
        "x-vivarium-opened: Quién apagó el farol\nx-vivarium-closes: Iris lo confiesa\n",
    )?;
    story_root(
        &run,
        "threads",
        "Thread",
        "La deuda",
        "x-vivarium-state: cerrado\n",
    )?;
    story_root(&run, "threads", "Thread", "El mapa", "")?;
    say(&run, PART_1, "Nadie sabe quién apagó El farol.")?;
    say(
        &run,
        PART_2,
        "En el cajón estaba El mapa. Y La deuda se saldó.",
    )?;
    run.open_work()?;
    let state = ask(&run, "read_story_state", json!({}))?;
    let open = &state["threads"]["open"];
    assert_eq!(open["openTotal"], 2, "a closed thread is not open");
    let farol = one(&open["open"], "name", "El farol");
    assert_eq!(farol["opened"], "Quién apagó el farol");
    assert_eq!(farol["expectedClose"], "Iris lo confiesa");
    assert_eq!(farol["state"], "open");
    assert_eq!(farol["plantedInDraft"], false);
    assert_eq!(
        farol["plantedNotReturned"], false,
        "it sits in the only chapter there is, so nothing has been waiting"
    );
    assert_eq!(
        one(&open["open"], "name", "El mapa")["plantedInDraft"],
        true
    );
    assert_eq!(one(&open["open"], "name", "La deuda"), &Value::Null);
    Ok(())
}

/// A chapter after the one Tidewater has, with one part.
fn a_later_chapter(run: &Run) -> Result<&'static str, Box<dyn std::error::Error>> {
    let part = "branches/ep3-harvest-festival/ch-06-theo/part-1.md";
    for (path, level) in [
        (
            "branches/ep3-harvest-festival/ch-06-theo/branch.md",
            "chapter",
        ),
        (part, "part"),
    ] {
        write(
            run,
            path,
            &format!(
                "---\ntype: Branch\nx-vivarium-level: {level}\nx-vivarium-order: 9\n---\n\nTheo barrió el muelle.\n"
            ),
        )?;
    }
    Ok(part)
}

#[test]
fn what_comes_back_with_other_words_is_not_said_to_be_planted_and_lost() -> Test {
    let run = started()?;
    narrative(&run)?;
    let later = a_later_chapter(&run)?;
    story_root(&run, "threads", "Thread", "El farol", "")?;
    write(
        &run,
        "roots/threads/el-mapa.md",
        &format!("---\ntype: Thread\ntitle: El mapa\n---\n\nVuelve [aquí](../../{later}).\n"),
    )?;
    say(&run, PART_1, "Nora miró El farol y El mapa.")?;
    run.open_work()?;
    let state = ask(&run, "read_story_state", json!({}))?;
    let planted = &state["threads"]["plantedNotReturned"];
    assert!(one(planted, "name", "El farol").is_object(), "{planted}");
    assert_eq!(one(planted, "name", "El mapa"), &Value::Null, "{planted}");
    Ok(())
}

#[test]
fn the_open_threads_are_capped_and_the_rest_counted() -> Test {
    let run = started()?;
    narrative(&run)?;
    for number in 0..45 {
        story_root(&run, "threads", "Thread", &format!("Hilo {number:02}"), "")?;
    }
    run.open_work()?;
    let state = ask(&run, "read_story_state", json!({}))?;
    let open = &state["threads"]["open"];
    assert_eq!(open["open"].as_array().map(Vec::len), Some(40));
    assert_eq!(open["openTotal"], 45);
    assert_eq!(open["truncated"], true);
    Ok(())
}

#[test]
fn the_story_state_gives_the_ai_each_parts_publication_state_and_the_calendar() -> Test {
    let run = story()?;
    let part_2 = run.space.path().join(WORK).join(PART_2);
    let source = fs::read_to_string(&part_2)?.replacen(
        "status: draft",
        "status: scheduled\nx-vivarium-planned: 2026-12-19",
        1,
    );
    fs::write(&part_2, source)?;
    run.open_work()?;
    let state = ask(&run, "read_story_state", json!({}))?;
    let tree = state["tree"].as_array().ok_or("no tree")?;
    let part = tree
        .iter()
        .find(|node| node["id"] == PART_2)
        .ok_or("part 2")?;
    assert_eq!(part["status"], "scheduled");
    assert_eq!(part["plannedFor"], "2026-12-19");
    assert_eq!(part["locked"], true);
    Ok(())
}

#[test]
fn the_story_state_lists_scheduled_and_published_parts_on_the_calendar() -> Test {
    let run = story()?;
    let part_2 = run.space.path().join(WORK).join(PART_2);
    let source = fs::read_to_string(&part_2)?.replacen(
        "status: draft",
        "status: scheduled\nx-vivarium-planned: 2026-12-19",
        1,
    );
    fs::write(&part_2, source)?;
    run.open_work()?;
    let state = ask(&run, "read_story_state", json!({}))?;
    let calendar = state["calendar"].as_array().ok_or("no calendar")?;
    let found = calendar
        .iter()
        .find(|entry| entry["branch"] == PART_2)
        .ok_or("on the calendar")?;
    assert_eq!(found["status"], "scheduled");
    assert_eq!(found["date"], "2026-12-19");
    assert!(
        calendar
            .iter()
            .any(|entry| entry["branch"] == PART_1 && entry["status"] == "published"),
        "the published part is there too"
    );
    Ok(())
}

#[test]
fn the_chronology_dates_parts_and_events_from_the_episodes_when_line_and_invents_nothing() -> Test {
    let run = started()?;
    narrative(&run)?;
    story_root(&run, "events", "Event", "El pacto", "")?;
    story_root(
        &run,
        "events",
        "Event",
        "La regata",
        "x-vivarium-when: día 3\n",
    )?;
    say(&run, PART_1, "Todo empezó con El pacto y La regata.")?;
    say(
        &run,
        EPISODE,
        "**Cuándo.** Primera semana de regatas, desde el sábado 28 de noviembre de 1998.",
    )?;
    run.open_work()?;
    let timeline = run.engine.work_timeline(WORK, None, None)?;
    assert_eq!(timeline.episodes.len(), 1);
    assert_eq!(timeline.episodes[0].from, "1998-11-28");
    assert!(timeline.parts.iter().all(|part| part.episode == Some(0)));
    let day = |name: &str| {
        timeline
            .events
            .iter()
            .find(|event| event.root.name == name)
            .and_then(|event| event.day.clone())
    };
    assert_eq!(day("El pacto").as_deref(), Some("1998-11-28"));
    // An event the author's own words already place by order keeps that place: no day is made up for it.
    assert_eq!(day("La regata"), None);
    Ok(())
}

// scenario: timeline-10
#[test]
fn the_chronology_reads_a_when_line_under_a_heading_the_escaletas_recognizer_names_for_the_part()
-> Test {
    let run = started()?;
    narrative(&run)?;
    // «1 (II)» names the second part of the first chapter, whose label is «Parte (II)»: a heading that holds no label of it.
    fs::write(
        run.space.path().join(WORK).join("outline.md"),
        "---\ntype: Outline\n---\n\n## Episodio 9: no es este\n\nNada.\n\n## 1 (II)\n\n**Cuándo.** El domingo 29 de noviembre de 1998.\n\nNora cuenta.\n",
    )?;
    run.open_work()?;
    let timeline = run.engine.work_timeline(WORK, None, None)?;
    assert_eq!(timeline.episodes.len(), 1);
    assert_eq!(timeline.episodes[0].from, "1998-11-29");
    let second = timeline
        .parts
        .iter()
        .find(|part| part.id == PART_2)
        .ok_or("the second part")?;
    assert_eq!(
        second.episode,
        Some(0),
        "the part takes the day its section gives"
    );
    Ok(())
}

// scenario: timeline-10
#[test]
fn the_chronology_still_reads_a_heading_that_only_holds_the_label_when_the_recognizer_names_nothing()
-> Test {
    let run = started()?;
    narrative(&run)?;
    fs::write(
        run.space.path().join(WORK).join("outline.md"),
        "---\ntype: Outline\n---\n\n## Lo de siempre: Parte (II)\n\n**Cuándo.** El lunes 30 de noviembre de 1998.\n",
    )?;
    run.open_work()?;
    let timeline = run.engine.work_timeline(WORK, None, None)?;
    assert_eq!(
        timeline.episodes.first().map(|day| day.from.as_str()),
        Some("1998-11-30")
    );
    Ok(())
}

#[test]
fn an_object_the_kit_tracks_runs_as_a_thread_from_the_part_that_plants_it() -> Test {
    let run = started()?;
    narrative(&run)?;
    story_root(&run, "objects", "Object", "El farol", "")?;
    say(&run, PART_1, "Nora encendió El farol.")?;
    run.open_work()?;
    let timeline = run.engine.work_timeline(WORK, None, None)?;
    let thread = timeline
        .threads
        .iter()
        .find(|thread| thread.root.name == "El farol")
        .ok_or("the object the story plants has no thread")?;
    assert!(thread.open_ended, "nothing closes it yet");
    assert_eq!(thread.start, Some(0), "it starts in the part that names it");
    Ok(())
}

/// What a read says of a root is a value of its answer: the part's own text may name it.
fn values(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::String(text) => found.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| values(item, found)),
        Value::Object(fields) => fields.values().for_each(|item| values(item, found)),
        _ => {}
    }
}

/// Every value of the reads that name roots, for the draft part of the work.
fn said_of_roots(run: &Run) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut found = Vec::new();
    for (name, arguments) in [
        (
            "read_task_context",
            json!({ "task": "chat", "branch": PART_2 }),
        ),
        ("read_story_state", json!({})),
        ("read_timeline", json!({})),
        ("read_knowledge", json!({ "branch": PART_2 })),
        ("read_knowledge", json!({ "branch": PART_2, "index": 0 })),
    ] {
        values(&ask(run, name, arguments)?, &mut found);
    }
    Ok(found)
}

const DEBT: (&str, &str) = ("La deuda", "roots/threads/la-deuda.md");
const ENVELOPE: (&str, &str) = ("El sobre", "roots/secrets/el-sobre.md");

/// A thread, and a secret Nora has always known, with one more line in each header.
fn debt_and_envelope(run: &Run, line: &str) -> Test {
    let known =
        "x-vivarium-known-by:\n  - who: \"/roots/characters/nora.md\"\n    since: \"always\"\n";
    story_root(run, "threads", "Thread", DEBT.0, line)?;
    story_root(
        run,
        "secrets",
        "Secret",
        ENVELOPE.0,
        &format!("{known}{line}"),
    )?;
    run.open_work()
}

/// Neither what the engine puts in a message by itself nor what it derives in any other read says a word
/// of a root set to never go to the team.
#[test]
fn what_is_set_to_never_is_in_no_read_nor_in_what_is_derived_from_it() -> Test {
    let run = started()?;
    narrative(&run)?;
    write(
        &run,
        "roots/characters/nora.md",
        "---\ntype: Character\ntitle: Nora\n---\n\nNora.\n",
    )?;
    say(&run, PART_2, "Nora miró El sobre. La deuda seguía ahí.")?;
    for (line, told) in [("", true), ("x-vivarium-context: never\n", false)] {
        debt_and_envelope(&run, line)?;
        let found = said_of_roots(&run)?;
        for (title, id) in [DEBT, ENVELOPE] {
            let there = found
                .iter()
                .any(|text| [title, id].contains(&text.as_str()));
            assert_eq!(there, told, "{title}: {found:?}");
        }
    }
    Ok(())
}

/// How many things each read says there are, for the reads that count roots.
fn counted(run: &Run) -> Result<[Value; 4], Box<dyn std::error::Error>> {
    Ok([
        ask(run, "read_setups", json!({}))?["itemsTotal"].take(),
        ask(run, "list_roots", json!({}))?["total"].take(),
        ask(run, "read_character_functions", json!({}))?["charactersTotal"].take(),
        ask(run, "read_decisions", json!({}))?["total"].take(),
    ])
}

/// A character, a thread and an object, each with `line` in its header.
fn three_roots(run: &Run, line: &str) -> Test {
    let nora = format!("---\ntype: Character\ntitle: Nora\n{line}---\n\nNora.\n");
    write(run, "roots/characters/nora.md", &nora)?;
    debt_and_envelope(run, line)
}

/// A total that goes down by one when a root is kept back would still say that it is there.
#[test]
fn what_is_set_to_never_is_not_counted_and_its_decided_words_do_not_go() -> Test {
    let run = started()?;
    narrative(&run)?;
    say(&run, PART_2, "Nora miró al faro.")?;
    say(&run, PART_1, "La deuda seguía ahí.")?;
    let line = json!({
        "date": "2026-12-03", "kind": "acceptClose", "branch": PART_2, "target": DEBT.1,
        "quote": "Nadie la paga.", "proposal": "La pagan en la verja.",
    });
    write(&run, ".vivarium/decisions.jsonl", &format!("{line}\n"))?;
    three_roots(&run, "")?;
    let before = counted(&run)?;
    three_roots(&run, "x-vivarium-context: never\n")?;
    let after = counted(&run)?;
    assert_eq!(before, [json!(1), json!(3), json!(1), json!(1)]);
    assert_eq!(after, [json!(0), json!(0), json!(0), json!(0)]);
    Ok(())
}

/// Two characters with one alias, and a place whose alias is in the name of a third; one of the two and
/// the third have `line` in their header.
fn sharing_an_alias(run: &Run, line: &str) -> Test {
    write(
        run,
        "roots/places/el-faro.md",
        "---\ntype: Place\ntitle: El faro viejo\nx-vivarium-alias: [Faro]\n---\n\nUna torre.\n",
    )?;
    for (file, name, line) in [
        ("theo", "Theo", ""),
        ("lena", "Lena", line),
        ("nora-faro", "Nora Faro", line),
    ] {
        let alias = if file == "nora-faro" {
            "Capi"
        } else {
            "Vigía"
        };
        write(
            run,
            &format!("roots/characters/{file}.md"),
            &format!(
                "---\ntype: Character\ntitle: {name}\nx-vivarium-alias: [{alias}]\n{line}---\n\n{name}.\n"
            ),
        )?;
    }
    run.open_work()
}

/// A root that cannot be read, one that another replaced and a note that waits in the archive.
const KEPT_BACK: [(&str, &str); 3] = [
    (
        "roots/characters/diario.md",
        "---\ntype: [Character\ntitle: Diario\n---\n",
    ),
    (
        "roots/characters/theodor.md",
        "---\ntype: Character\ntitle: Theodor\nstatus: deprecated\nsuperseded_by: theo.md\nx-vivarium-context: never\n---\n\nVea a [Nadie](nadie.md).\n",
    ),
    (
        "archive/marejada.md",
        "---\ntype: Character\ntitle: Marejada\nx-vivarium-context: never\n---\n",
    ),
];

fn write_all(run: &Run, files: &[(&str, &str)]) -> Test {
    files
        .iter()
        .try_for_each(|(file, source)| write(run, file, source))
}

/// What the health of the work says of several roots at once names none that is kept back.
#[test]
fn the_health_the_team_reads_names_no_root_kept_from_it() -> Test {
    let run = started()?;
    narrative(&run)?;
    sharing_an_alias(&run, "")?;
    let told = ask(&run, "read_story_state", json!({}))?["health"].to_string();
    assert!(
        told.contains("Lena") && told.contains("Nora Faro"),
        "{told}"
    );
    write_all(&run, &KEPT_BACK)?;
    sharing_an_alias(&run, "x-vivarium-context: never\n")?;
    let health = ask(&run, "read_story_state", json!({}))?["health"].take();
    let told = health.to_string();
    for name in [
        "Lena",
        "Nora Faro",
        "lena",
        "nora-faro",
        "diario",
        "Theodor",
        "Marejada",
    ] {
        assert!(!told.contains(name), "{name}: {told}");
    }
    let listed = health["findings"].as_array().map(Vec::len);
    assert_eq!(health["count"], listed.unwrap_or_default());
    Ok(())
}

/// A header that cannot be read cannot say that its root may go.
#[test]
fn a_root_whose_header_cannot_be_read_is_not_named() -> Test {
    let run = started()?;
    narrative(&run)?;
    write(
        &run,
        "roots/threads/la-deuda.md",
        "---\ntype: Thread\ntitle: [La deuda\nx-vivarium-context: never\n---\n\nNadie la paga.\n",
    )?;
    run.open_work()?;
    let said = ask(&run, "list_roots", json!({}))?.to_string();
    assert!(!said.contains("deuda"), "{said}");
    Ok(())
}

#[test]
fn who_knows_a_root_set_to_never_is_refused_by_name() -> Test {
    let run = started()?;
    narrative(&run)?;
    debt_and_envelope(&run, "x-vivarium-context: never\n")?;
    let server = lock(&run.engine.server).vivarium.clone();
    let asked = json!({ "root": ENVELOPE.1 });
    let refused = server.ok_or("no serving work")?.try_tool(
        "read_knowledge",
        asked.as_object().cloned().unwrap_or_default(),
    );
    assert_eq!(refused.is_error, Some(true));
    assert!(text(&refused).contains("never"));
    Ok(())
}

/// What someone knows comes to the pack as names: when the file of one is an original of the bring-in, the
/// pack says so, and the reply that starts with it is marked.
#[test]
fn a_name_that_comes_from_an_original_says_so_in_the_pack() -> Test {
    let run = started()?;
    narrative(&run)?;
    let knows =
        "x-vivarium-known-by:\n  - who: \"/roots/characters/nora.md\"\n    since: \"always\"\n";
    story_root(&run, "characters", "Character", "Nora", "")?;
    say(&run, PART_2, "Nora miró al suelo.")?;
    for (folder, expected) in [
        ("secrets", Value::Null),
        ("archive", json!("roots/archive")),
    ] {
        story_root(&run, folder, "Secret", "El sobre", knows)?;
        run.open_work()?;
        let asked = json!({ "task": "chat", "branch": PART_2 });
        let pack = ask(&run, "read_task_context", asked)?;
        assert_eq!(pack["whoKnowsWhat"]["source"], expected, "{pack}");
    }
    Ok(())
}
