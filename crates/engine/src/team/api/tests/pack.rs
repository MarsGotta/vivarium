//! The context packs, asked through the real tool on a real author space: what each task is given,
//! how much of it, what a draft changes against a published part, what a scene narrows it to and what a
//! scoped run is never given.

use std::fs;

use serde_json::{Value, json};

use crate::base::locks::lock;
use crate::material::api::tests::canon_of;
use crate::notebook::api::tests::decisions::{DECISION, decision, told, write};
use crate::team::api::tests::tool_server::{
    CHAPTER, EPISODE, FileSnapshot, PART_1, PART_2, Run, Test, WORK, text,
};
use crate::text::scenes::{SceneAction, SceneData};
use crate::voice::preferences::PreferenceEdit;

fn path(run: &Run, part: &str) -> std::path::PathBuf {
    run.space.path().join(WORK).join(part)
}

fn source(run: &Run, part: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(path(run, part))?)
}

const OUTLINE: &str = "---\ntype: Outline\n---\n\n# Parte 1\n\nLa farera apaga el faro.\n\n# Parte 2\n\nIris se queda en el muelle y Nora sube a la barca.\n\n# Parte 9\n\nEl pueblo se despide.\n";
const TRANSCRIPT: &str = "<html><head><title>Noche de las luces</title></head><body>\
<h1>Episodio 1</h1><p>NORA: Te dejé la llave.</p><p>IRIS &rarr; NORA: ¿Qué llave?</p>\
<p>La marea subía.</p><hr><p>NORA: Es la de la barca.</p></body></html>";

fn call(
    run: &Run,
    name: &str,
    arguments: Value,
) -> Result<(bool, Value), Box<dyn std::error::Error>> {
    let vivarium = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let answer = vivarium.try_tool(name, arguments.as_object().cloned().unwrap_or_default());
    let said = text(&answer);
    let failed = answer.is_error == Some(true);
    let value = serde_json::from_str(&said).unwrap_or(Value::String(said));
    Ok((failed, value))
}

fn pack(run: &Run, task: &str, branch: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let (failed, value) = call(
        run,
        "read_task_context",
        json!({"task": task, "branch": branch}),
    )?;
    assert!(!failed, "{task} {branch}: {value}");
    Ok(value)
}

/// A work with two characters and a secret that Nora knows since the published part and Iris since the
/// draft, an outline with a section per part, the author's rules, a canon document, two scenes in the
/// draft and a decision in force.
fn packed() -> Result<Run, Box<dyn std::error::Error>> {
    let run = told()?;
    add_roots(&run)?;
    write(&run, "outline.md", OUTLINE)?;
    let before = source(&run, PART_2)?;
    fs::write(
        path(&run, PART_2),
        before.replace("—Me quedo.\n", "—Me quedo.\n\n* * *\n"),
    )?;
    run.open_work()?;
    set_scenes(&run)?;
    add_rules(&run)?;
    add_style(&run)?;
    Ok(run)
}

fn add_style(run: &Run) -> Test {
    run.engine
        .edit_style_caps(None, "- Prohibido: gasóleo\n- Dialecto: neutro")?;
    canon_of(&run.engine, WORK, "noche-de-las-luces.html", TRANSCRIPT)?;
    Ok(())
}

fn add_roots(run: &Run) -> Test {
    for name in ["nora", "iris"] {
        let title = name[..1].to_uppercase() + &name[1..];
        write(
            run,
            &format!("roots/characters/{name}.md"),
            &format!("---\ntype: Character\ntitle: {title}\n---\n\n{title}.\n"),
        )?;
    }
    write(
        run,
        "roots/secrets/cartas.md",
        &format!(
            "---\ntype: Secret\ntitle: Las cartas\nx-vivarium-known-by:\n  - who: ../characters/nora.md\n    since: ../../{PART_1}\n  - who: ../characters/iris.md\n    since: ../../{PART_2}\n---\n\nEl fajo.\n"
        ),
    )?;
    Ok(())
}

fn set_scenes(run: &Run) -> Test {
    let view = run.engine.open_branch(WORK, PART_2)?;
    run.engine.scene_action(
        WORK,
        PART_2,
        &view.revision,
        SceneAction::Set {
            scene: 0,
            data: SceneData {
                when: Some("la víspera".to_owned()),
                place: Some("El muelle".to_owned()),
                present: vec!["Iris".to_owned(), "Nora".to_owned()],
                kind: Some("conversation".to_owned()),
            },
        },
    )?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    run.engine.scene_action(
        WORK,
        PART_2,
        &view.revision,
        SceneAction::Set {
            scene: 1,
            data: SceneData {
                when: None,
                place: None,
                present: vec!["Nora".to_owned()],
                kind: Some("intimacy".to_owned()),
            },
        },
    )?;
    Ok(())
}

fn add_rules(run: &Run) -> Test {
    for (rule, scene) in [
        ("Nada de reproches fuera de lugar", "intimacy"),
        ("Diálogo que se entienda", ""),
        ("Golpes cortos", "fight"),
    ] {
        run.engine.add_preference(&PreferenceEdit {
            rule: rule.into(),
            scene: scene.into(),
            before: "Siempre llegas tarde".into(),
            after: "Se quedó mirando la puerta".into(),
        })?;
    }
    Ok(())
}

fn keys(value: &Value) -> Vec<&str> {
    value
        .as_object()
        .map(|object| object.keys().map(String::as_str).collect())
        .unwrap_or_default()
}

fn scene_id(run: &Run, index: usize) -> Result<String, Box<dyn std::error::Error>> {
    let (_, listed) = call(run, "list_scenes", json!({"branch": PART_2}))?;
    listed["parts"][0]["scenes"][index]["id"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| "the scene has no id".into())
}

/// The pieces of the pack, in the order the file names them.
fn pieces(pack: &Value) -> Vec<String> {
    keys(pack)
        .into_iter()
        .filter(|key| !["task", "branch", "scene", "omitted", "fullReads", "note"].contains(key))
        .map(str::to_owned)
        .collect()
}

fn same(pack: &Value, expected: &[&str]) {
    let mut found = pieces(pack);
    let mut wanted: Vec<String> = expected.iter().map(|key| (*key).to_owned()).collect();
    found.sort();
    wanted.sort();
    assert_eq!(found, wanted, "{} of {}", pack["task"], pack["branch"]);
    let named = pack["fullReads"]
        .as_object()
        .map_or(0, serde_json::Map::len);
    assert_eq!(
        named,
        wanted.len(),
        "every piece names the read that gives it whole"
    );
}

const WRITE: &[&str] = &[
    "part",
    "decisions",
    "preferences",
    "caps",
    "episodePlan",
    "previousPart",
    "whoKnowsWhat",
    "threads",
    "outline",
    "voice",
    "canon",
    "sceneChecks",
    "tone",
    "partNotes",
    "roots",
    "whereWeAre",
];
const REVIEW: &[&str] = &[
    "part",
    "decisions",
    "preferences",
    "caps",
    "episodePlan",
    "previousPart",
    "whoKnowsWhat",
    "threads",
    "voice",
    "canon",
    "sceneChecks",
    "tone",
    "partNotes",
    "roots",
    "whereWeAre",
];
const PLAN: &[&str] = &[
    "part",
    "episodePlan",
    "outline",
    "threads",
    "decisions",
    "whoKnowsWhat",
    "previousPart",
    "characterFunctions",
    "setups",
    "seed",
    "tone",
    "partNotes",
    "roots",
    "whereWeAre",
];
const CLOSE: &[&str] = &[
    "part",
    "decisions",
    "episodePlan",
    "threads",
    "whoKnowsWhat",
    "whereWeAre",
    "preferences",
    "voice",
    "canon",
    "characterFunctions",
    "setups",
    "partNotes",
    "roots",
];
const CHAT: &[&str] = &[
    "part",
    "decisions",
    "episodePlan",
    "whoKnowsWhat",
    "threads",
    "preferences",
    "caps",
    "previousPart",
    "outline",
    "voice",
    "canon",
    "sceneChecks",
    "seed",
    "tone",
    "partNotes",
    "roots",
    "whereWeAre",
];

#[test]
fn each_task_is_given_the_pieces_it_needs_and_no_others() -> Test {
    let run = packed()?;
    for (task, branch, expected) in [
        ("write", PART_2, WRITE),
        ("review", PART_2, REVIEW),
        ("plan", EPISODE, PLAN),
        ("close", PART_1, CLOSE),
        ("chat", PART_2, CHAT),
    ] {
        same(&pack(&run, task, branch)?, expected);
    }
    Ok(())
}

#[test]
fn the_pack_says_what_the_files_say() -> Test {
    let run = packed()?;
    let write = pack(&run, "write", PART_2)?;

    assert_eq!(write["episodePlan"]["text"], "Guía de la rama.");
    assert!(
        write["episodePlan"]["parts"]
            .as_array()
            .is_some_and(|parts| parts.iter().any(|part| part["id"] == PART_1))
    );
    let outline = write["outline"]["text"].as_str().unwrap_or_default();
    assert_eq!(write["outline"]["matched"], true, "{}", write["outline"]);
    assert!(outline.contains("Iris se queda en el muelle"));
    assert!(!outline.contains("El pueblo se despide"), "{outline}");
    assert!(!outline.contains("apaga el faro"));

    let before = &write["previousPart"]["part"];
    assert_eq!(before["id"], PART_1);
    assert_eq!(before["draft"], false);
    assert!(
        before["end"]
            .as_str()
            .is_some_and(|end| end.contains("La parte publicada."))
    );

    let decisions = &write["decisions"];
    assert_eq!(decisions["inForce"][0]["name"], "Nora espera sola");
    let phrases = decisions["avoidPhrases"].to_string();
    assert!(phrases.contains("Iris esperaba con Nora") && phrases.contains("esperaban juntas"));

    assert_eq!(write["caps"]["dialogueDialect"], "neutro");
    let rules: Vec<&str> = write["preferences"]["rules"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|rule| rule["rule"].as_str())
        .collect();
    assert!(
        rules.contains(&"Nada de reproches fuera de lugar")
            && rules.contains(&"Diálogo que se entienda")
    );
    assert!(
        !rules.contains(&"Golpes cortos"),
        "no scene of this part is a fight: {rules:?}"
    );
    assert_eq!(
        write["preferences"]["forKinds"],
        json!(["conversation", "intimacy"])
    );

    let canon = write["canon"]["lines"].to_string();
    assert!(canon.contains("Te dejé la llave"), "{canon}");
    assert_eq!(write["part"]["scenesTotal"], 2);
    Ok(())
}

#[test]
fn a_draft_and_a_published_part_are_told_apart() -> Test {
    let run = packed()?;
    let draft = pack(&run, "review", PART_2)?;
    assert_eq!(draft["part"]["published"], false);
    assert_eq!(draft["part"]["locked"], false);
    assert!(
        draft["part"]["textRule"]
            .as_str()
            .is_some_and(|rule| rule.contains("A draft"))
    );
    let iris = draft["whoKnowsWhat"]["roots"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|root| root["name"] == "Iris")
        .ok_or("no Iris")?;
    assert_eq!(iris["knownOnlyThroughADraft"], json!(["Las cartas"]));
    assert_eq!(iris["learnsHere"], json!(["Las cartas"]));

    let published = pack(&run, "close", PART_1)?;
    assert_eq!(published["part"]["published"], true);
    assert_eq!(published["part"]["locked"], true);
    assert!(
        published["part"]["textRule"]
            .as_str()
            .is_some_and(|rule| rule.contains("locked"))
    );
    let nora = draft["whoKnowsWhat"]["roots"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|root| root["name"] == "Nora")
        .ok_or("no Nora")?;
    assert_eq!(nora["knownOnlyThroughADraft"], json!([]));

    // A retired decision is no longer in force: its phrases are not to be avoided.
    write(
        &run,
        DECISION,
        &decision(&["Iris esperaba con Nora"], "retirada"),
    )?;
    let retired = pack(&run, "write", PART_2)?;
    assert_eq!(retired["decisions"]["inForce"], json!([]));
    assert_eq!(retired["decisions"]["avoidPhrases"], json!([]));
    Ok(())
}

#[test]
fn a_scene_narrows_the_pack_to_who_is_there_and_the_rules_of_its_kind() -> Test {
    let run = packed()?;
    let id = scene_id(&run, 1)?;
    let (failed, narrow) = call(
        &run,
        "read_task_context",
        json!({"task": "write", "branch": PART_2, "scene": id}),
    )?;
    assert!(!failed, "{narrow}");

    let roots: Vec<&str> = narrow["whoKnowsWhat"]["roots"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|root| root["name"].as_str())
        .collect();
    assert_eq!(roots, ["Nora"], "only the person present in the scene");
    assert_eq!(narrow["whoKnowsWhat"]["scopedToScene"], true);
    assert_eq!(narrow["preferences"]["forKinds"], json!(["intimacy"]));
    assert_eq!(narrow["canon"]["forCharacters"], json!(["Nora"]));
    assert_eq!(narrow["part"]["sceneInFocus"]["kind"], "intimacy");
    assert_eq!(narrow["scene"], json!(id));
    let before = &narrow["previousPart"]["scene"];
    assert_eq!(before["index"], 0);
    assert!(
        before["end"]
            .as_str()
            .is_some_and(|end| end.contains("Me quedo")),
        "{before}"
    );

    let whole = pack(&run, "write", PART_2)?;
    assert_eq!(whole["whoKnowsWhat"]["scopedToScene"], false);
    assert!(
        whole["whoKnowsWhat"]["roots"]
            .as_array()
            .map_or(0, Vec::len)
            > 1
    );
    Ok(())
}

/// The part before made a draft again: something a review of the second part may not read.
fn unpublish_the_part_before(run: &Run) -> Test {
    let before = source(run, PART_1)?;
    fs::write(
        path(run, PART_1),
        before.replace("status: stable", "status: draft"),
    )?;
    Ok(())
}

#[test]
fn a_review_is_given_the_end_of_the_published_part_before() -> Test {
    let run = packed()?;
    let vivarium = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let review = vivarium.reviewing(PART_2).ok_or("no review server")?;
    let asked = json!({"task": "review", "branch": PART_2});
    let answer = review.try_tool(
        "read_task_context",
        asked.as_object().cloned().unwrap_or_default(),
    );
    let pack: Value = serde_json::from_str(&text(&answer))?;
    assert!(
        pack["previousPart"]["part"]["end"]
            .as_str()
            .is_some_and(|end| end.contains("La parte publicada.")),
        "{pack}"
    );
    Ok(())
}

#[test]
fn what_a_scoped_run_may_not_read_is_never_put_in_its_pack() -> Test {
    let run = packed()?;
    unpublish_the_part_before(&run)?;
    let vivarium = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let review = vivarium.reviewing(PART_2).ok_or("no review server")?;
    let ask = |branch: &str| {
        let answer = review.try_tool(
            "read_task_context",
            json!({"task": "review", "branch": branch})
                .as_object()
                .cloned()
                .unwrap_or_default(),
        );
        (answer.is_error == Some(true), text(&answer))
    };

    let (failed, said) = ask(PART_2);
    assert!(!failed, "{said}");
    let own: Value = serde_json::from_str(&said)?;
    assert_eq!(own["previousPart"]["part"]["withheld"], true);
    assert!(own["previousPart"]["part"].get("end").is_none());
    assert!(
        !said.contains("La parte publicada."),
        "the part before is not in it"
    );

    // The branch of another part is refused, as read_branch refuses it.
    let (failed, said) = ask(PART_1);
    assert!(failed && said.contains("this run is about"), "{said}");

    // The same pack, asked with every read open, has it.
    let open = pack(&run, "review", PART_2)?;
    assert!(
        open["previousPart"]["part"]["end"]
            .as_str()
            .is_some_and(|end| end.contains("La parte publicada."))
    );
    Ok(())
}

fn refused(run: &Run, arguments: Value) -> Result<bool, Box<dyn std::error::Error>> {
    let (failed, said) = call(run, "read_task_context", arguments)?;
    assert!(!said.to_string().contains("secreto"), "{said}");
    Ok(failed)
}

#[test]
fn an_id_that_leaves_the_work_is_refused_and_nothing_is_read() -> Test {
    let run = packed()?;
    let outside = tempfile::tempdir()?;
    fs::write(
        outside.path().join("secret.md"),
        "---\ntype: Branch\n---\nsecreto\n",
    )?;
    let absolute = outside
        .path()
        .join("secret.md")
        .to_string_lossy()
        .into_owned();
    for branch in [
        "../index.md",
        "../../vivarium.yml",
        "branches/../index.md",
        "/etc/passwd",
        absolute.as_str(),
        "",
    ] {
        assert!(
            refused(&run, json!({"task": "write", "branch": branch}))?,
            "{branch}"
        );
    }
    Ok(())
}

#[test]
fn a_scene_that_is_not_the_parts_and_a_task_that_is_not_one_are_refused() -> Test {
    let run = packed()?;
    for scene in ["../x", "/etc/passwd", "nope"] {
        assert!(
            refused(
                &run,
                json!({"task": "write", "branch": PART_2, "scene": scene})
            )?,
            "{scene}"
        );
    }
    // A scene of another part is not this part's; an unknown task or argument is no request.
    let other = json!({"task": "write", "branch": PART_1, "scene": scene_id(&run, 0)?});
    assert!(refused(&run, other)?);
    assert!(refused(&run, json!({"task": "dance", "branch": PART_2}))?);
    assert!(refused(
        &run,
        json!({"task": "write", "branch": PART_2, "path": "/etc/passwd"})
    )?);
    Ok(())
}

#[test]
fn a_pack_never_passes_its_cap_however_much_the_work_holds() -> Test {
    let run = packed()?;
    let long = "esperaban juntas en el muelle ".repeat(12);
    for number in 0..40 {
        write(
            &run,
            &format!("roots/decisions/d{number}.md"),
            &format!(
                "---\ntype: Decision\ntitle: Decisión {number}\nx-vivarium-decided-on: 2026-12-10\nx-vivarium-decided-by: Lena\nx-vivarium-decision: {long}\nx-vivarium-replaces: {long}\nx-vivarium-retired-phrases:\n  - {long}{number}\n  - {long}{number}b\nx-vivarium-state: decidida\n---\n\nCuerpo.\n"
            ),
        )?;
        write(
            &run,
            &format!("roots/characters/c{number}.md"),
            &format!("---\ntype: Character\ntitle: Persona {number}\n---\n\n{long}\n"),
        )?;
        run.engine.add_preference(&PreferenceEdit {
            rule: format!("Regla {number} {long}"),
            scene: String::new(),
            before: long.clone(),
            after: long.clone(),
        })?;
    }
    for task in ["write", "review", "plan", "close", "chat"] {
        let said = pack(&run, task, PART_2)?.to_string();
        assert!(
            said.chars().count() <= 56_000,
            "{task} is {} characters",
            said.chars().count()
        );
    }
    let write = pack(&run, "write", PART_2)?;
    assert!(write["decisions"]["inForce"].as_array().map_or(0, Vec::len) <= 14);
    assert!(
        write["decisions"]["avoidPhrases"]
            .as_array()
            .map_or(0, Vec::len)
            <= 100
    );
    assert!(write["preferences"]["rules"].as_array().map_or(0, Vec::len) <= 12);
    assert!(
        write["decisions"]["inForceTotal"].as_u64().unwrap_or(0) >= 40,
        "the total is still told"
    );
    Ok(())
}

#[test]
fn the_pack_writes_nothing() -> Test {
    let run = packed()?;
    let before = crate::team::api::tests::tool_server::files(run.space.path())?;
    for task in ["write", "review", "plan", "close", "chat"] {
        pack(&run, task, PART_2)?;
        pack(&run, task, CHAPTER)?;
    }
    let after = crate::team::api::tests::tool_server::files(run.space.path())?;
    // The cache is rebuilt by reading; the author's files are what must not move.
    let files = |all: &FileSnapshot| {
        all.iter()
            .filter(|(path, _)| !path.to_string_lossy().contains("index.sqlite"))
            .cloned()
            .collect::<Vec<_>>()
    };
    let (before, after) = (files(&before), files(&after));
    for (path, bytes) in &after {
        let was = before.iter().find(|(old, _)| old == path);
        assert!(
            was.is_some_and(|(_, old)| old == bytes),
            "{} changed",
            path.display()
        );
    }
    assert_eq!(after.len(), before.len());
    Ok(())
}

#[test]
fn a_review_run_is_given_no_text_of_a_part_it_cannot_read_by_any_tool() -> Test {
    let run = packed()?;
    unpublish_the_part_before(&run)?;
    let other = source(&run, PART_1)?;
    let sentences: Vec<&str> = other
        .lines()
        .map(str::trim)
        .filter(|line| line.chars().count() > 12 && !line.starts_with("---") && !line.contains(':'))
        .collect();
    assert!(!sentences.is_empty(), "the other part has prose to leak");
    let vivarium = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let review = vivarium.reviewing(PART_2).ok_or("no review server")?;
    for (tool, arguments) in [
        ("read_decisions", json!({})),
        ("read_style", json!({"branch": PART_2})),
        ("read_character_functions", json!({})),
        ("read_setups", json!({})),
        ("read_scene_checks", json!({})),
        ("read_timeline", json!({})),
        (
            "read_task_context",
            json!({"task": "review", "branch": PART_2}),
        ),
        (
            "read_task_context",
            json!({"task": "close", "branch": PART_2}),
        ),
    ] {
        let answer = review.try_tool(tool, arguments.as_object().cloned().unwrap_or_default());
        let said = text(&answer);
        for sentence in &sentences {
            assert!(!said.contains(sentence), "{tool} quotes {sentence:?}");
        }
    }
    Ok(())
}
