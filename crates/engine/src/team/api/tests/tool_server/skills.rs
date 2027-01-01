//! The author's skills and the guides of the craft, as a review is offered them.

use super::*;

fn put_skills(space: &Path) -> Test {
    let skill = space.join("skills/oficio");
    fs::create_dir_all(skill.join("references"))?;
    fs::create_dir_all(skill.join("scripts"))?;
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: oficio\ndescription: \"Úsala al escribir o revisar ficción.\"\n---\n\n# Oficio\n\nCada observación lleva su cita.\n",
    )?;
    fs::write(
        skill.join("references/reglas.md"),
        "Regla 8: cada observación con su cita.\n",
    )?;
    fs::write(skill.join("scripts/mantener.rb"), "puts 'no se ejecuta'\n")?;
    fs::write(space.join("secreto.md"), "fuera de la skill\n")?;
    symlink(space.join("secreto.md"), skill.join("references/fuera.md"))?;
    Ok(())
}

/// A review's server of the open work, as an assistant connects to it.
async fn reviewing_client(run: &Run) -> Result<(Client, Running), Box<dyn Error>> {
    let whole = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let reviewing = whole.reviewing(PART_2).ok_or("no review server")?;
    let running = tools::start(reviewing).ok_or("no server")?;
    let config = Config {
        url: format!("http://{}/mcp", running.address),
        address: running.address,
        token: running.token.to_string(),
    };
    Ok((connect(&config).await?, running))
}

/// A skill the model asks for that is not there is answered with a refusal and is no failure of the
/// run: a consistency check does not end as unavailable for it.
#[test]
fn a_refused_skill_read_does_not_void_the_run() -> Test {
    let run = opened()?;
    let whole = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let reviewing = whole.reviewing(PART_2).ok_or("no review server")?;
    let (refused, outcome) = reviewing.call_as_agent(
        "read_skill",
        json!({ "name": "nada" })
            .as_object()
            .cloned()
            .unwrap_or_default(),
    );
    assert_eq!(refused.is_error, Some(true));
    assert_eq!(outcome, Some(ReviewStage::Error));
    let (_, listed) = reviewing.call_as_agent("list_skills", serde_json::Map::new());
    assert_eq!(listed, Some(ReviewStage::Error));
    // A refused read of anything else is told to the model the same way (round 6, refused-reads-in-reviews)...
    let (other, outcome) = reviewing.call_as_agent("read_root", serde_json::Map::new());
    assert_eq!(other.is_error, Some(true));
    assert_eq!(outcome, Some(ReviewStage::Error));
    // ...and so is a proposal with something wrong in it: the model corrects it and goes on.
    let (wrong, proposal) = reviewing.call_as_agent("propose_comment", serde_json::Map::new());
    assert_eq!(wrong.is_error, Some(true));
    assert_eq!(proposal, Some(ReviewStage::Error));
    Ok(())
}

/// What `list_skills` answers, as the assistant reads it.
async fn listed_skills(client: &Client) -> Result<Value, Box<dyn Error>> {
    let answer = call(client, "list_skills", json!({})).await?;
    Ok(serde_json::from_str::<Value>(&text(&answer))?["skills"].clone())
}

#[tokio::test]
async fn a_review_is_offered_the_skill_tools_and_they_only_read() -> Test {
    let run = opened()?;
    let (client, _server) = reviewing_client(&run).await?;
    let tools = client.peer().list_tools(None).await?.tools;
    for name in ["list_skills", "read_skill"] {
        let tool = tools.iter().find(|tool| tool.name == name).ok_or(name)?;
        let read_only = tool
            .annotations
            .as_ref()
            .and_then(|notes| notes.read_only_hint);
        assert_eq!(read_only, Some(true), "{name} does not say it only reads");
    }
    assert_eq!(listed_skills(&client).await?, json!([]));
    Ok(())
}

#[tokio::test]
async fn a_review_reads_the_authors_skills_and_nothing_outside_them() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    let before = files(run.space.path())?;
    let (client, _server) = reviewing_client(&run).await?;
    assert_eq!(
        listed_skills(&client).await?,
        json!([{
            "name": "oficio",
            "kind": "skill",
            "description": "Úsala al escribir o revisar ficción.",
            "source": "space",
            "mode": "whenNeeded",
            "hidden": false
        }])
    );
    let skill = call(&client, "read_skill", json!({ "name": "oficio" })).await?;
    assert!(text(&skill).contains("Cada observación lleva su cita."));
    let path = json!({ "name": "oficio", "path": "references/reglas.md" });
    let reference = call(&client, "read_skill", path).await?;
    assert_eq!(text(&reference), "Regla 8: cada observación con su cita.\n");
    check_skill_refusals(&client).await?;
    let (after, before) = (files(run.space.path())?, before);
    assert_eq!(
        outside_the_cache(after),
        outside_the_cache(before),
        "reading a skill wrote nothing"
    );
    Ok(())
}

/// A space whose guides are readable and whose other files are not the chat's to read.
fn put_guides(space: &Path) -> Test {
    fs::create_dir_all(space.join("escritura"))?;
    fs::create_dir_all(space.join("marca"))?;
    fs::write(
        space.join("escritura/guia.md"),
        "Cierra la escena en el gesto.\n",
    )?;
    fs::write(
        space.join("origen.md"),
        "# Origen\n\nDe dónde sale cada archivo.\n",
    )?;
    fs::write(space.join("AGENTS.md"), "# Ria\n\nPara otros agentes.\n")?;
    fs::write(space.join("marca/guia.md"), "# Marca\n")?;
    Ok(())
}

#[tokio::test]
async fn a_review_lists_and_reads_the_guides_of_the_craft() -> Test {
    let run = opened()?;
    put_guides(run.space.path())?;
    let (client, _server) = reviewing_client(&run).await?;
    let listed = listed_skills(&client).await?;
    let names: Vec<&str> = listed
        .as_array()
        .ok_or("a list")?
        .iter()
        .filter_map(|skill| skill["name"].as_str())
        .collect();
    assert_eq!(names, ["escritura/guia", "origen"]);
    assert_eq!(listed[0]["kind"], "guide");
    let guide = call(&client, "read_skill", json!({ "name": "escritura/guia" })).await?;
    assert_eq!(text(&guide), "Cierra la escena en el gesto.\n");
    Ok(())
}

#[tokio::test]
async fn a_review_is_refused_the_files_that_address_other_agents_and_changes_nothing() -> Test {
    let run = opened()?;
    put_guides(run.space.path())?;
    let before = files(run.space.path())?;
    let (client, _server) = reviewing_client(&run).await?;
    for name in [
        "AGENTS",
        "AGENTS.md",
        "marca/guia",
        "../AGENTS",
        "escritura/../AGENTS",
    ] {
        let refused = call(&client, "read_skill", json!({ "name": name })).await?;
        assert_eq!(refused.is_error, Some(true), "{name}");
        assert!(!text(&refused).contains("otros agentes"));
    }
    assert_eq!(
        outside_the_cache(files(run.space.path())?),
        outside_the_cache(before)
    );
    Ok(())
}

/// What a snapshot holds of the space apart from the engine's own `.vivarium/` folders.
fn outside_the_cache(snapshot: FileSnapshot) -> FileSnapshot {
    let own = |path: &Path| {
        path.components()
            .any(|part| part.as_os_str() == ".vivarium")
    };
    snapshot
        .into_iter()
        .filter(|(path, _)| !own(path))
        .collect()
}

async fn check_skill_refusals(client: &Client) -> Test {
    for arguments in [
        json!({ "name": "oficio", "path": "scripts/mantener.rb" }),
        json!({ "name": "oficio", "path": "../../secreto.md" }),
        json!({ "name": "oficio", "path": "/etc/hosts" }),
        json!({ "name": "oficio", "path": "references/fuera.md" }),
        json!({ "name": "../skills/oficio" }),
        json!({ "name": "nada" }),
        json!({ "name": "oficio", "extra": 1 }),
    ] {
        let refused = call(client, "read_skill", arguments.clone()).await?;
        assert_eq!(refused.is_error, Some(true), "{arguments}");
        assert!(!text(&refused).contains("fuera de la skill"));
    }
    Ok(())
}

async fn refused_names(client: &Client, name: &str) -> Result<Vec<bool>, Box<dyn Error>> {
    let mut answers = Vec::new();
    for arguments in [
        json!({ "name": name }),
        json!({ "name": name, "path": "references/reglas.md" }),
    ] {
        answers.push(call(client, "read_skill", arguments).await?.is_error == Some(true));
    }
    Ok(answers)
}

#[tokio::test]
async fn a_skill_the_author_turned_off_is_neither_listed_nor_read() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    run.engine.set_skill_mode("oficio", SkillMode::Never)?;
    let (client, _server) = reviewing_client(&run).await?;
    assert_eq!(listed_skills(&client).await?, json!([]));
    assert_eq!(refused_names(&client, "oficio").await?, [true, true]);
    run.engine.set_skill_mode("oficio", SkillMode::Always)?;
    assert_eq!(listed_skills(&client).await?[0]["mode"], "always");
    assert_eq!(refused_names(&client, "oficio").await?, [false, false]);
    Ok(())
}

#[test]
fn the_modes_of_a_skill_are_only_for_the_skills_of_the_space() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    assert_eq!(run.engine.skills()?.len(), 1);
    assert!(run.engine.set_skill_mode("nada", SkillMode::Never).is_err());
    run.engine.set_skill_mode("oficio", SkillMode::Never)?;
    assert_eq!(run.engine.skills()?[0].mode, SkillMode::Never);
    Ok(())
}

fn put_outside_skills(space: &Path) -> Test {
    for outside in [
        "redes-calendario",
        "piezas-marca-2026",
        "Redes",
        "adredes",
        "marcador",
    ] {
        let folder = space.join("skills").join(outside);
        fs::create_dir_all(&folder)?;
        fs::write(folder.join("SKILL.md"), "---\ndescription: fuera\n---\n")?;
    }
    Ok(())
}

fn hidden_names(run: &Run) -> Result<Vec<String>, Box<dyn Error>> {
    Ok(run
        .engine
        .skills()?
        .into_iter()
        .filter(|skill| skill.hidden)
        .map(|skill| skill.name)
        .collect())
}

#[test]
fn a_skill_with_redes_or_marca_as_one_of_its_words_is_hidden_by_default() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    put_outside_skills(run.space.path())?;
    assert_eq!(
        hidden_names(&run)?,
        ["Redes", "piezas-marca-2026", "redes-calendario"],
        "any word counts, a word inside another does not"
    );
    Ok(())
}

#[test]
fn an_explicit_choice_wins_over_the_default_and_only_what_differs_is_kept() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    put_outside_skills(run.space.path())?;
    run.engine.set_skill_hidden("redes-calendario", false)?;
    run.engine.set_skill_hidden("oficio", true)?;
    assert_eq!(
        hidden_names(&run)?,
        ["Redes", "oficio", "piezas-marca-2026"]
    );
    run.engine.set_skill_hidden("oficio", false)?;
    assert!(run.engine.set_skill_hidden("nada", true).is_err());
    let kept: Value =
        serde_json::from_slice(&fs::read(run.space.path().join(".vivarium/space.json"))?)?;
    assert_eq!(kept["hiddenSkills"], json!({ "redes-calendario": false }));
    Ok(())
}

async fn offered_names(client: &Client) -> Result<Vec<String>, Box<dyn Error>> {
    let all = listed_skills(client).await?;
    let names = all.as_array().into_iter().flatten();
    Ok(names
        .filter_map(|skill| skill["name"].as_str().map(str::to_owned))
        .collect())
}

#[tokio::test]
async fn a_hidden_skill_is_not_listed_whatever_its_mode() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    put_outside_skills(run.space.path())?;
    run.engine
        .set_skill_mode("redes-calendario", SkillMode::Always)?;
    run.engine.set_skill_hidden("oficio", true)?;
    let (client, _server) = reviewing_client(&run).await?;
    assert_eq!(offered_names(&client).await?, ["adredes", "marcador"]);
    Ok(())
}

#[tokio::test]
async fn a_hidden_skill_is_refused_by_name_and_with_a_path_until_it_is_shown() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    put_outside_skills(run.space.path())?;
    run.engine.set_skill_hidden("oficio", true)?;
    let (client, _server) = reviewing_client(&run).await?;
    for hidden in ["redes-calendario", "oficio"] {
        assert_eq!(refused_names(&client, hidden).await?, [true, true]);
    }
    run.engine.set_skill_hidden("oficio", false)?;
    assert_eq!(refused_names(&client, "oficio").await?, [false, false]);
    Ok(())
}

#[tokio::test]
async fn the_work_serving_the_open_comments_offers_no_skills() -> Test {
    let run = opened()?;
    put_skills(run.space.path())?;
    let client = run.client().await?;
    assert_eq!(client.peer().list_tools(None).await?.tools.len(), 6);
    assert_eq!(
        call(&client, "read_skill", json!({ "name": "oficio" }))
            .await?
            .is_error,
        Some(true)
    );
    Ok(())
}
