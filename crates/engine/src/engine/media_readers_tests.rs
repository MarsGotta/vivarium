//! Round 7, roots-media-team-tools-other-readers: whatever gives a model the text of her files says a
//! picture, a sound or a film in words and never names a file. The tools are asked on a real author
//! space whose root, document, branch and where-we-are all hold media.

use std::fs;

use serde_json::{Value, json};

use super::tool_server_tests::{PART_2, Run, Test, WORK, opened, text};

const NORA: &str = "roots/characters/nora.md";
const PICTURE: &str = "nora.assets/retrato-secreto.png";
const VOICE: &str = "nora.assets/voz-secreta.m4a";
const BODY_PICTURE: &str = "![Nora junto al faro](nora.assets/cuerpo-secreto.png)";

fn write(run: &Run, relative: &str, text: &str) -> Test {
    let path = run.space.path().join(WORK).join(relative);
    fs::create_dir_all(path.parent().ok_or("no folder")?)?;
    fs::write(path, text)?;
    Ok(())
}

/// A root with a picture, a cover and a sound in its header and a picture in its text; a document, the
/// where-we-are and the draft part with a media line of their own.
fn with_media() -> Result<Run, Box<dyn std::error::Error>> {
    let run = opened()?;
    write(
        &run,
        NORA,
        &format!(
            "---\ntype: Character\ntitle: Nora\nstatus: draft\nx-vivarium-picture: {PICTURE}\nx-vivarium-picture-alt: Nora de perfil\nx-vivarium-cover: {PICTURE}\nx-vivarium-media:\n  - file: {VOICE}\n    caption: Su voz\n---\n\nNora cerró el cuaderno.\n\n{BODY_PICTURE}\n"
        ),
    )?;
    write(
        &run,
        "zeed.md",
        &format!("---\ntype: Zeed\n---\n\nUna ciudad de mareas.\n\n{BODY_PICTURE}\n"),
    )?;
    write(
        &run,
        "where-we-are.md",
        &format!("---\ntype: State\n---\n\nLa marea sube.\n\n{BODY_PICTURE}\n"),
    )?;
    let part = run.space.path().join(WORK).join(PART_2);
    let source = fs::read_to_string(&part)?;
    fs::write(&part, format!("{source}\n{BODY_PICTURE}\n"))?;
    run.open_work()?;
    Ok(run)
}

fn asked(run: &Run, reviewing: bool, name: &str, arguments: &Value) -> String {
    let server = if reviewing {
        run.tools().and_then(|whole| whole.reviewing(PART_2))
    } else {
        run.tools()
    };
    let Some(server) = server else {
        return "no tools".to_owned();
    };
    let object = arguments.as_object().cloned().unwrap_or_default();
    text(&server.try_tool(name, object))
}

#[test]
fn no_tool_gives_a_model_a_path_to_a_media_file() -> Test {
    let run = with_media()?;
    let part = json!({ "branch": PART_2 });
    let calls = [
        (false, "read_root", json!({ "root": NORA })),
        (false, "list_roots", json!({})),
        (false, "read_where_we_are", json!({})),
        (false, "read_work_document", json!({})),
        (false, "read_story_state", json!({})),
        (
            false,
            "read_task_context",
            json!({ "task": "review", "branch": PART_2 }),
        ),
        (true, "query_graph", json!({})),
        (true, "read_branch", part.clone()),
        (
            true,
            "read_task_context",
            json!({ "task": "review", "branch": PART_2 }),
        ),
        (true, "read_root", json!({ "root": NORA })),
    ];
    let mut told = String::new();
    for (reviewing, name, arguments) in &calls {
        let said = asked(&run, *reviewing, name, arguments);
        for leak in [
            "assets",
            "secreto",
            "x-vivarium-picture",
            "x-vivarium-cover",
            ".png",
            ".m4a",
        ] {
            assert!(!said.contains(leak), "{name} gave a model «{leak}»: {said}");
        }
        told.push_str(&said);
    }
    // What the author wrote beside the media still goes: the words stand in for the files.
    for stand_in in [
        "[imagen: Nora junto al faro]",
        "[audio: Su voz]",
        "[imagen: Nora de perfil]",
    ] {
        assert!(told.contains(stand_in), "no tool said {stand_in}: {told}");
    }
    Ok(())
}

#[test]
fn the_rule_leaves_what_has_nothing_to_say_as_it_is() {
    let plain = json!({ "text": "Nora.\n\nUn faro.", "n": 3 }).to_string();
    assert_eq!(crate::roots::words_in_an_answer(&plain), plain);
    assert_eq!(crate::roots::words_in_an_answer("Una línea."), "Una línea.");
    let inside = json!({ "roots": [{ "source": format!("---\ntype: Character\ntitle: N\nx-vivarium-picture: {PICTURE}\n---\n\nTexto.\n\n{BODY_PICTURE}\n") }] }).to_string();
    let said = crate::roots::words_in_an_answer(&inside);
    assert!(!said.contains("assets"), "{said}");
    assert!(said.contains("[imagen: Nora junto al faro]"), "{said}");
}

#[test]
fn a_line_of_media_is_said_in_words() {
    let line =
        crate::roots::words_for_a_model("![Nora junto al faro](nora.assets/cuerpo-secreto.png)");
    assert_eq!(line, "[imagen: Nora junto al faro]");
}
