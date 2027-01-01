//! What the reads answer and what a proposed comment leaves, in the file and in the app.

use super::*;

fn branch_ids(listed: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let value: Value = serde_json::from_str(listed)?;
    let ids = value["branches"]
        .as_array()
        .ok_or("no branches")?
        .iter()
        .filter_map(|branch| branch["id"].as_str().map(str::to_owned))
        .collect();
    Ok(ids)
}

pub(super) fn comments(space: &Path) -> Result<Vec<Comment>, Box<dyn Error>> {
    let leaves: Value = serde_json::from_str(&fs::read_to_string(space.join(LEAVES))?)?;
    Ok(serde_json::from_value(leaves["comments"].clone())?)
}

#[tokio::test]
async fn the_read_tools_answer_with_the_files_as_they_are_saved() -> Test {
    let run = opened()?;
    let before = files(run.space.path())?;
    let client = run.client().await?;

    let listed = text(&call(&client, "list_branches", json!({})).await?);
    check_listing(&listed)?;
    let work = run.space.path().join(WORK);
    let prose = text(&call(&client, "read_branch", json!({ "branch": PART_2 })).await?);
    assert_eq!(
        prose,
        prose_of(&fs::read_to_string(work.join(PART_2))?),
        "the prose of part 2 as saved"
    );
    let where_we_are = text(&call(&client, "read_where_we_are", json!({})).await?);
    assert_eq!(where_we_are, WHERE_WE_ARE, "«Dónde estamos» as saved");
    assert_eq!(
        files(run.space.path())?,
        before,
        "reading changed a file of the space"
    );
    Ok(())
}

fn check_listing(listed: &str) -> Test {
    assert_eq!(
        branch_ids(listed)?,
        [EPISODE, CHAPTER, PART_1, PART_2],
        "every branch of the work, in tree order"
    );
    let branches: Value = serde_json::from_str(listed)?;
    assert_eq!(
        branches["branches"][0]["status"],
        Value::Null,
        "the episode only holds a plan: it is no draft and no published part"
    );
    assert_eq!(branches["branches"][0]["role"], "plan");
    assert_eq!(branches["branches"][2]["role"], "text");
    assert_eq!(
        branches["branches"][1]["status"], "draft",
        "the chapter keeps its own saved status"
    );
    assert_eq!(
        branches["branches"][2]["status"], "stable",
        "part 1 is published"
    );
    let part_2 = &branches["branches"][3];
    assert_eq!(part_2["level"], "part", "part 2 is a part");
    assert_eq!(
        part_2["status"], "draft",
        "part 2 is a draft, as its file records"
    );

    Ok(())
}

#[tokio::test]
async fn a_comment_on_a_fragment_reaches_the_leaves_file_and_the_app() -> Test {
    let run = open_with_bell_root()?;
    let branch = run.engine.open_branch(WORK, PART_2)?;
    let before = files(run.space.path())?;
    let client = run.client().await?;

    let answer = call(
        &client,
        "propose_comment",
        json!({ "branch": PART_2, "quote": QUOTE, "label": "continuidad", "rationale": RATIONALE, "proposal": PROPOSAL, "root": ROOT }),
    )
    .await?;
    assert_eq!(
        answer.is_error,
        Some(false),
        "the proposal is kept: {}",
        text(&answer)
    );

    let path = run.space.path().join(LEAVES);
    check_comment(&path, &answer)?;
    check_event(&run)?;
    let cards = run.engine.branch_comments(WORK, PART_2, &branch.revision)?;
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].comment.quote, QUOTE);
    assert_eq!(
        cards[0].ranges.len(),
        1,
        "the review panel can highlight the quote"
    );
    let mut after = files(run.space.path())?;
    after.retain(|(file, _)| file != &path);
    assert_eq!(after, before, "only the branch's leaves file was added");
    Ok(())
}

fn open_with_bell_root() -> Result<Run, Box<dyn Error>> {
    let run = started()?;
    let root = run.space.path().join(WORK).join(ROOT);
    fs::create_dir_all(root.parent().ok_or("no root folder")?)?;
    fs::write(root, "---\ntype: Object\ntitle: La campana\n---\n")?;
    run.open_work()?;
    Ok(run)
}

fn check_comment(path: &Path, answer: &CallToolResult) -> Test {
    let leaves: Value = serde_json::from_slice(&fs::read(path)?)?;
    assert_eq!(leaves["version"], 1, "the file is version 1");
    let stored = &leaves["comments"][0];
    let returned: Value = serde_json::from_str(&text(answer))?;
    assert_eq!(returned, json!({ "id": stored["id"], "status": "open" }));
    assert_eq!(
        stored["author"], "ai",
        "the comment was proposed by an agent"
    );
    assert_eq!(stored["label"], "continuidad");
    assert_eq!(stored["root"], ROOT);
    assert_eq!(stored["quote"], QUOTE);
    assert_eq!(stored["rationale"], RATIONALE);
    assert_eq!(stored["proposal"], PROPOSAL);
    assert_eq!(stored["status"], "open");
    assert_eq!(stored["reason"], Value::Null);
    assert_eq!(stored["thread"], json!([]));
    assert_eq!(
        stored["createdAt"], "2026-12-09T12:00:00Z",
        "the moment the app's clock gave"
    );
    let prefix = stored["prefix"].as_str().ok_or("no prefix")?;
    let suffix = stored["suffix"].as_str().ok_or("no suffix")?;
    let anchored = format!("{prefix}{QUOTE}{suffix}");
    assert_eq!(
        PROSE_2.matches(&anchored).count(),
        1,
        "the quote with its context is in the prose once"
    );
    assert!(prefix.chars().count() <= 32);
    assert!(suffix.chars().count() <= 32);
    Ok(())
}

fn check_event(run: &Run) -> Test {
    let event = run.events.recv_timeout(Duration::from_secs(5))?;
    let EngineEvent::Team(TeamEvent::CommentCreated(created)) = event else {
        return Err("the app was told something else".into());
    };
    assert_eq!(
        created.branch_id, PART_2,
        "the app is told which branch the comment is on"
    );
    assert_eq!(
        created.comment.quote, QUOTE,
        "the app is told what the comment says"
    );
    Ok(())
}

#[test]
fn tools_3_opening_a_work_recovers_an_interrupted_leaves_write() -> Test {
    let run = started()?;
    let file = run.space.path().join(LEAVES);
    let folder = file.parent().ok_or("no leaves folder")?;
    fs::create_dir_all(folder)?;
    let backup = folder.join(".part-2.md.json.vivarium-old-123-0");
    let saved = b"{\"version\":1,\"comments\":[]}\n";
    fs::write(&backup, saved)?;
    run.engine.open_work(WORK)?;
    assert_eq!(fs::read(file)?, saved);
    assert!(!backup.exists());
    Ok(())
}

#[tokio::test]
async fn review_4_continuity_without_a_root_of_this_work_is_refused() -> Test {
    let run = opened()?;
    let before = files(run.space.path())?;
    let client = run.client().await?;
    let proposal = json!({
        "branch": PART_2, "quote": QUOTE, "label": "continuidad", "rationale": RATIONALE
    });
    let answer = call(&client, "propose_comment", proposal.clone()).await?;
    assert_eq!(answer.is_error, Some(true));
    for root in [ROOT, PART_2, "../other/roots/objects/campana.md"] {
        let mut proposal = proposal.clone();
        proposal["root"] = json!(root);
        let answer = call(&client, "propose_comment", proposal).await?;
        assert_eq!(answer.is_error, Some(true), "accepted {root}");
    }
    assert_eq!(files(run.space.path())?, before);
    Ok(())
}

#[tokio::test]
async fn the_tools_are_four_reads_and_one_comment() -> Test {
    let run = started()?;
    run.open_work()?;
    let client = run.client().await?;
    let tools = client.peer().list_tools(None).await?.tools;

    assert_eq!(
        names(&tools),
        [
            "list_branches",
            "read_branch",
            "read_where_we_are",
            "read_story_state",
            "propose_comment",
            "read_more"
        ],
        "the tools are the allowlist"
    );
    for tool in tools[..4].iter().chain(&tools[5..]) {
        let read_only = tool
            .annotations
            .as_ref()
            .and_then(|notes| notes.read_only_hint);
        assert_eq!(
            read_only,
            Some(true),
            "{} does not say it only reads",
            tool.name
        );
    }
    let proposal = &tools[4];
    let read_only = proposal
        .annotations
        .as_ref()
        .and_then(|notes| notes.read_only_hint);
    assert_ne!(read_only, Some(true), "propose_comment is not a read");
    Ok(())
}

#[tokio::test]
async fn comments_proposed_at_once_for_one_branch_are_all_kept() -> Test {
    let run = started()?;
    git(run.space.path(), &["init", "-q"])?;
    assert!(run.engine.open_work(WORK)?.keeps_versions);
    run.open_work()?;
    let branch_file = run.space.path().join(WORK).join(PART_2);
    let before = fs::read(&branch_file)?;
    let client = run.client().await?;
    propose_concurrently(&client).await?;
    check_concurrent_comments(&run)?;
    assert_eq!(fs::read(branch_file)?, before);
    Ok(())
}

async fn propose_concurrently(client: &Client) -> Test {
    let mut proposals = tokio::task::JoinSet::new();
    for quote in QUOTES {
        let peer = client.peer().clone();
        let arguments =
            json!({ "branch": PART_2, "quote": quote, "label": "oficio", "rationale": RATIONALE });
        let request = request("propose_comment", arguments)?;
        proposals.spawn(async move { peer.call_tool(request).await });
    }
    while let Some(joined) = proposals.join_next().await {
        let answer = joined??;
        assert_eq!(
            answer.is_error,
            Some(false),
            "a proposal of the eight was refused: {}",
            text(&answer)
        );
    }

    Ok(())
}

fn check_concurrent_comments(run: &Run) -> Test {
    let space = run.space.path();
    let mut kept: Vec<String> = comments(space)?
        .into_iter()
        .map(|comment| comment.quote)
        .collect();
    kept.sort();
    let mut wanted: Vec<String> = QUOTES.iter().map(|quote| (*quote).to_owned()).collect();
    wanted.sort();
    assert_eq!(
        kept, wanted,
        "the leaves file of part 2 holds the eight comments"
    );
    run.engine.shutdown();
    assert_eq!(
        git(space, &["show", &format!("HEAD:{LEAVES}")])?,
        fs::read(space.join(LEAVES))?,
        "the shared store queues the appended leaves for the closing version"
    );
    Ok(())
}

fn git(space: &Path, args: &[&str]) -> Result<Vec<u8>, Box<dyn Error>> {
    let output = Command::new("git")
        .current_dir(space)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(args)
        .output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
    }
    Ok(output.stdout)
}

#[tokio::test]
async fn tools_3_markdown_and_rendered_quotes_have_the_same_editor_placement() -> Test {
    let run = opened()?;
    let source = "\nLa *campana* sonó antes del amanecer.\n";
    fs::write(
        run.space.path().join(WORK).join(PART_2),
        part(2, "draft", source),
    )?;
    let client = run.client().await?;
    for quote in ["La *campana* sonó", "La campana sonó"] {
        let result = call(
            &client,
            "propose_comment",
            json!({
                "branch": PART_2, "quote": quote, "label": "oficio", "rationale": RATIONALE
            }),
        )
        .await?;
        assert_eq!(result.is_error, Some(false), "{}", text(&result));
    }
    let branch = run.engine.open_branch(WORK, PART_2)?;
    let cards = run.engine.branch_comments(WORK, PART_2, &branch.revision)?;
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].comment.quote, "La campana sonó");
    assert_eq!(cards[0].ranges.len(), 1);
    assert_eq!(cards[0].ranges, cards[1].ranges);
    Ok(())
}

#[tokio::test]
async fn tools_3_a_saved_comment_detaches_before_the_editor_first_loads_it() -> Test {
    let run = opened()?;
    let branch = run.space.path().join(WORK).join(PART_2);
    let prefix = "La misma frase precede de nuevo ";
    let original = format!("{prefix}{QUOTE} y nadie dijo nada más.");
    let repeat = format!("{prefix}{QUOTE} y el viento lo borró todo.");
    fs::write(
        &branch,
        part(2, "draft", &format!("\n{original}\n\n{repeat}\n")),
    )?;
    let client = run.client().await?;
    let answer = call(
        &client,
        "propose_comment",
        json!({
            "branch": PART_2, "quote": QUOTE, "label": "oficio", "rationale": RATIONALE, "proposal": PROPOSAL
        }),
    )
    .await?;
    assert_eq!(answer.is_error, Some(false), "{}", text(&answer));

    fs::write(&branch, part(2, "draft", &format!("\n{repeat}\n")))?;
    let shown = run.engine.open_branch(WORK, PART_2)?;
    let cards = run.engine.branch_comments(WORK, PART_2, &shown.revision)?;
    assert_eq!(cards.len(), 1);
    assert!(
        cards[0].ranges.is_empty(),
        "the surviving repeat must not take over"
    );
    assert_eq!(cards[0].comment.quote, QUOTE);
    Ok(())
}

/// claude-live-edges: a read of the part under review that meets the moment a save has moved the file
/// aside is tried once more, and the model gets the text.
#[test]
fn a_read_of_the_reviewed_part_during_a_save_is_tried_once_more() -> Test {
    let run = opened()?;
    let whole = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let reviewing = whole.reviewing(PART_2).ok_or("no review server")?;
    let part = run.space.path().join(WORK).join(PART_2);
    let aside = part.with_file_name(".part-2.md.vivarium-old-1-1");
    fs::rename(&part, &aside)?;
    let (back, there) = (aside.clone(), part.clone());
    tools::on_reading_again(move || {
        let _ = fs::rename(back, there);
    });
    let arguments = json!({ "branch": PART_2 })
        .as_object()
        .cloned()
        .unwrap_or_default();

    let (read, _) = reviewing.call_as_agent("read_branch", arguments.clone());

    assert_ne!(read.is_error, Some(true), "{}", text(&read));
    assert!(text(&read).contains("Cuando la campana dio las diez"));
    // A part that stays away is refused after the second try, and the model is told.
    fs::rename(&part, &aside)?;
    let (refused, _) = reviewing.call_as_agent("read_branch", arguments);
    assert_eq!(refused.is_error, Some(true));
    fs::rename(&aside, &part)?;
    Ok(())
}

#[tokio::test]
async fn a_tool_reads_a_part_with_its_header_image_said_in_brackets_and_never_the_picture() -> Test
{
    let run = started()?;
    let file = run.space.path().join(WORK).join(PART_2);
    let source = fs::read_to_string(&file)?;
    fs::write(
        &file,
        vivarium_core::with_part_cover_alt(
            &vivarium_core::with_part_cover(&source, Some("part-2.assets/c.png"))
                .unwrap_or_default(),
            "El faro al amanecer",
        )
        .unwrap_or_default(),
    )?;
    run.open_work()?;
    let client = run.client().await?;
    let prose = text(&call(&client, "read_branch", json!({ "branch": PART_2 })).await?);
    assert!(
        prose.starts_with("[imagen de cabecera: El faro al amanecer]\n\n"),
        "{prose}"
    );
    assert!(
        !prose.contains("assets") && !prose.contains("c.png"),
        "{prose}"
    );
    assert!(
        prose.ends_with(prose_of(&fs::read_to_string(&file)?)),
        "the prose follows the line"
    );
    Ok(())
}
