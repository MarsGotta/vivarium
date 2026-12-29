//! What is approved is firm where the work comes out together (E154, P23): one text approved and one
//! in draft, read by each place that asks whether what a text says is settled. In installments the
//! same approval settles nothing.

use serde_json::json;

use super::graph_search_tests::{Tidewater, ask, said};
use super::relation_scenes_tests::{NORA, PART_1, PART_2, RELATION, Test, WORK};
use crate::payload::BranchStatus;

/// Tidewater with its first part approved and its second in draft, released as `released` says.
fn guide(released: &str) -> Result<Tidewater, Box<dyn std::error::Error>> {
    let work = Tidewater::new()?;
    work.write(
        "species.md",
        &format!("---\ntype: Species\nx-vivarium-species: long-form-narrative\nx-vivarium-released: {released}\n---\n"),
    )?;
    work.change(PART_1, "status: stable", "status: approved")?;
    work.write(
        "outline.md",
        "---\ntype: Outline\n---\n\n# Escaleta\n\nDe Nora.\n",
    )?;
    work.change(
        RELATION,
        "x-vivarium-alias: [Ellas dos]",
        &format!("x-vivarium-alias: [Ellas dos]\nsources:\n  - resource: ../../{PART_1}"),
    )?;
    Ok(work)
}

fn node(
    work: &Tidewater,
    id: &str,
) -> Result<crate::payload::BranchNode, Box<dyn std::error::Error>> {
    let nodes = work.engine().open_work(WORK)?.nodes;
    Ok(nodes
        .into_iter()
        .find(|node| node.id == id)
        .ok_or(id.to_owned())?)
}

#[test]
fn e154_the_tree_says_which_texts_are_firm() -> Test {
    for (released, approved_is_firm, states) in [("together", true, 3), ("installments", false, 1)]
    {
        let work = guide(released)?;
        assert_eq!(node(&work, PART_1)?.firm, approved_is_firm, "{released}");
        assert!(!node(&work, PART_2)?.firm, "{released}");
        let firm = work.engine().open_work(WORK)?.firm_statuses;
        assert_eq!(firm.len(), states, "{released}");
        assert!(firm.contains(&BranchStatus::Published));
    }
    Ok(())
}

#[test]
fn e154_a_branch_with_no_text_is_firm_once_all_it_holds_is() -> Test {
    let work = guide("together")?;
    let holder = "branches/ep3-harvest-festival/ch-05-iris/branch.md";
    let text = "Iris acompaña a Nora hasta el muelle. Ninguna de las dos nombra las cartas.";
    assert!(!node(&work, holder)?.firm);
    work.change(holder, text, "")?;
    assert!(
        !node(&work, holder)?.firm,
        "one of its texts is still a draft"
    );
    work.change(PART_2, "status: draft", "status: approved")?;
    assert!(node(&work, holder)?.firm);
    Ok(())
}

#[test]
fn e154_the_map_the_timeline_and_the_metrics_read_an_approved_text_as_firm() -> Test {
    for (released, firm) in [("together", true), ("installments", false)] {
        let work = guide(released)?;
        let engine = work.engine();
        let timeline = serde_json::to_value(engine.work_timeline(WORK, None, None)?)?;
        let parts = timeline["parts"].as_array().ok_or("parts")?;
        let part = parts.iter().find(|part| part["id"] == PART_1);
        assert_eq!(part.ok_or("no part")?["draft"], !firm, "{released}");
        let metrics = serde_json::to_value(engine.work_metrics(WORK, None)?)?;
        let columns = metrics["board"]["columns"].as_array().into_iter().flatten();
        let column = columns.into_iter().find(|one| one["part"]["id"] == PART_1);
        assert_eq!(column.ok_or("no column")?["firm"], firm, "{released}");
    }
    Ok(())
}

#[test]
fn e154_the_scenes_and_the_relationship_read_an_approved_text_as_firm() -> Test {
    for (released, firm) in [("together", true), ("installments", false)] {
        let work = guide(released)?;
        let chat = work.chat(PART_2)?;
        let scenes = ask(&chat, "list_scenes", &json!({ "branch": PART_1 }))?;
        assert_eq!(scenes["parts"][0]["draft"], !firm, "{released} {scenes}");
        let map = serde_json::to_value(work.engine().work_map(WORK, None, None)?)?;
        let edges = map["edges"].as_array().ok_or("edges")?;
        let edge = edges.iter().find(|edge| edge["relationshipId"] == RELATION);
        let kind = &edge.ok_or("no edge")?["kind"];
        assert_eq!(kind == "draft", !firm, "{released} {kind}");
    }
    Ok(())
}

#[test]
fn e154_the_assistants_are_told_an_approved_text_is_no_draft() -> Test {
    for (released, firm) in [("together", true), ("installments", false)] {
        let work = guide(released)?;
        let chat = work.chat(PART_2)?;
        let listed = ask(&chat, "list_branches", &json!({}))?;
        let branches = listed["branches"].as_array().ok_or("branches")?;
        let part = branches
            .iter()
            .find(|one| one["id"] == PART_1)
            .ok_or("no part")?;
        assert_eq!(part["status"], "approved");
        assert_eq!(part["published"], firm, "{released}");
        let current = &ask(&chat, "read_story_state", &json!({}))?["currentPart"];
        assert_eq!(current["lastPublished"]["id"] == PART_1, firm, "{current}");
        let known = ask(&chat, "read_knowledge", &json!({ "root": NORA }))?;
        assert_eq!(
            known.to_string().contains("\"onlyInDraft\":true"),
            !firm,
            "{known}"
        );
    }
    Ok(())
}

#[test]
fn e154_a_second_reading_may_read_an_approved_text_and_the_outline_calls_it_approved() -> Test {
    for (released, firm) in [("together", true), ("installments", false)] {
        let work = guide(released)?;
        let review = work.review(PART_2)?;
        let (refused, answer) = said(&review, "read_branch", &json!({ "branch": PART_1 }));
        assert_eq!(!refused, firm, "{released} {answer}");
        let outline = serde_json::to_value(work.engine().document_view(
            WORK,
            "outline.md",
            "2026-12-11",
        )?)?;
        let outline = outline.to_string();
        assert_eq!(
            outline.contains("\"aprobado\""),
            firm,
            "{released} {outline}"
        );
    }
    Ok(())
}
