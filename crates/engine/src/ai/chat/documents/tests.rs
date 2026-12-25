use std::fs;

use super::*;
use crate::ai::chat::{ChatBranch, ChatStage, ChatTurn};

const SOURCE: &str = "---\ntype: Outline\ntitle: Escaleta\n---\n\nLa salida es hoy.\n";
const AT: &str = "2026-12-10";
const ID: &str = "d1f6c02f-46a9-4c55-834c-ea4ba68c6090";
type Test = Result<(), Box<dyn std::error::Error>>;

struct Fixture {
    _folder: tempfile::TempDir,
    work: Directory,
    kit: Kit,
    conversation: Conversation,
    proposal: ChatProposal,
}

fn turn_with(proposal: ChatProposal) -> ChatTurn {
    ChatTurn {
        id: "turn".to_owned(),
        branch: Some(ChatBranch {
            id: String::new(),
            label: String::new(),
        }),
        quote: None,
        question: String::new(),
        model: None,
        reading: Vec::new(),
        answer: String::new(),
        stage: ChatStage::Done,
        reset_at: None,
        proposals: vec![proposal],
        branch_proposals: Vec::new(),
        selection: None,
        anchor: None,
        sent: None,
        given: Vec::new(),
        citations: Vec::new(),
        opens: None,
        prepare: false,
    }
}

impl Fixture {
    fn open() -> Result<Self, Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        fs::write(folder.path().join(OUTLINE), SOURCE)?;
        let work = Directory::open(folder.path())?;
        let kit = crate::kit::default_kit()?.kit;
        let proposal = proposal(
            &work,
            &kit,
            &[],
            DocumentProposal {
                target: OUTLINE.to_owned(),
                quote: "hoy".to_owned(),
                replacement: "mañana".to_owned(),
                rationale: "Un día más.".to_owned(),
                field: None,
            },
        )?;
        let conversation = Conversation {
            model: None,
            pinned: false,
            version: 1,
            id: ID.to_owned(),
            title: "Escaleta".to_owned(),
            updated_at: AT.to_owned(),
            turns: vec![turn_with(proposal.clone())],
        };
        Ok(Self {
            _folder: folder,
            work,
            kit,
            conversation,
            proposal,
        })
    }
}

fn reopen(work: &Directory) -> Result<(Sidecar, Conversation), EngineError> {
    let file = super::super::file(work, ID)?;
    let conversation = file.decode::<Conversation>()?.ok_or_else(bad_quote)?;
    Ok((file, conversation))
}

fn stage_with_outside_edit(
    decision: &mut DocumentDecision<'_>,
    conversation: &mut Conversation,
    id: &str,
) -> Test {
    let proposal = find(conversation, id)?;
    proposal.pending =
        Some(decision.prepare(proposal, Some("el viernes".to_owned()), AT.to_owned())?);
    let mut file = super::super::file(decision.work, ID)?;
    file.save(decision.store, conversation).map_err(refused)?;
    fs::write(
        decision.work.path().join(OUTLINE),
        SOURCE.replace("hoy", "el jueves"),
    )?;
    assert!(matches!(
        decision.write_pending(conversation, &mut file, id),
        Err(EngineError::ExternalEditConflict)
    ));
    Ok(())
}

#[test]
fn chat_2_a_refused_write_leaves_the_card_rejectable() -> Test {
    let Fixture {
        _folder,
        work,
        kit,
        mut conversation,
        proposal,
    } = Fixture::open()?;
    let mut store = Store::default();
    let mut decision = DocumentDecision {
        work: &work,
        kit: &kit,
        types: &[],
        store: &mut store,
    };
    stage_with_outside_edit(&mut decision, &mut conversation, &proposal.id)?;
    let (mut file, mut reopened) = reopen(&work)?;
    decision.decide(
        &mut reopened,
        &mut file,
        &proposal.id,
        ChatAction::Reject { reason: None },
        AT.to_owned(),
    )?;
    assert_eq!(
        find(&mut reopened, &proposal.id)?.status,
        ChatDecision::Rejected
    );
    assert_eq!(source(&work, OUTLINE)?, SOURCE.replace("hoy", "el jueves"));
    Ok(())
}

fn accept(shown: ChatProposal, replacement: &str) -> ChatAction {
    ChatAction::Accept {
        shown: Box::new(shown),
        replacement: replacement.to_owned(),
    }
}

fn applied_and_waiting(
    decision: &mut DocumentDecision<'_>,
    conversation: &mut Conversation,
    proposal: ChatProposal,
) -> Test {
    let mut file = super::super::file(decision.work, ID)?;
    let id = proposal.id.clone();
    let log = decision.work.path().join(".vivarium/decisions.jsonl");
    fs::create_dir_all(&log)?;
    decision.decide(
        conversation,
        &mut file,
        &id,
        accept(proposal, "el viernes"),
        AT.to_owned(),
    )?;
    assert_eq!(
        source(decision.work, OUTLINE)?,
        SOURCE.replace("hoy", "el viernes")
    );
    fs::remove_dir(log)?;
    Ok(())
}

#[test]
fn chat_2_an_applied_rewrite_can_finish_its_log_after_reopening() -> Test {
    let Fixture {
        _folder,
        work,
        kit,
        mut conversation,
        proposal,
    } = Fixture::open()?;
    let mut store = Store::default();
    let mut decision = DocumentDecision {
        work: &work,
        kit: &kit,
        types: &[],
        store: &mut store,
    };
    let id = proposal.id.clone();
    applied_and_waiting(&mut decision, &mut conversation, proposal)?;
    let outside = SOURCE.replace("hoy", "el viernes, después de comer");
    fs::write(work.path().join(OUTLINE), &outside)?;
    finish_reopened(&mut decision, &id)?;
    assert_eq!(source(&work, OUTLINE)?, outside);
    let log = fs::File::open(work.path().join(".vivarium/decisions.jsonl"))?;
    let recorded: serde_json::Value = serde_json::from_reader(log)?;
    assert_eq!(recorded["accepted"], "el viernes");
    assert_eq!(recorded["rewritten"], true);
    Ok(())
}

fn finish_reopened(decision: &mut DocumentDecision<'_>, id: &str) -> Test {
    let (mut file, mut reopened) = reopen(decision.work)?;
    let shown = find(&mut reopened, id)?.clone();
    let pending = shown.pending.as_ref().ok_or_else(bad_quote)?;
    assert!(pending.applied);
    let replacement = pending.replacement.clone().ok_or_else(bad_quote)?;
    decision.decide(
        &mut reopened,
        &mut file,
        id,
        accept(shown, &replacement),
        AT.to_owned(),
    )?;
    assert_eq!(find(&mut reopened, id)?.status, ChatDecision::Accepted);
    Ok(())
}

const ROOT: &str = "roots/characters/nora.md";
const ROOT_SOURCE: &str =
    "---\ntype: Character\ntitle: Nora\nx-vivarium-role: Vigía\n---\n\nNora miró el agua.\n";

fn root_conversation(proposal: &ChatProposal) -> Conversation {
    Conversation {
        version: 1,
        id: ID.to_owned(),
        title: "Nora".to_owned(),
        updated_at: AT.to_owned(),
        model: None,
        pinned: false,
        turns: vec![ChatTurn {
            id: "turn".to_owned(),
            branch: Some(ChatBranch {
                id: String::new(),
                label: String::new(),
            }),
            quote: None,
            question: String::new(),
            model: None,
            reading: Vec::new(),
            answer: String::new(),
            stage: ChatStage::Done,
            reset_at: None,
            proposals: vec![proposal.clone()],
            branch_proposals: Vec::new(),
            selection: None,
            anchor: None,
            sent: None,
            given: Vec::new(),
            citations: Vec::new(),
            opens: None,
            prepare: false,
        }],
    }
}

#[test]
fn history_1_accepting_a_proposal_on_a_root_marks_it_confirmed_that_day() -> Test {
    let folder = tempfile::tempdir()?;
    fs::create_dir_all(folder.path().join("roots/characters"))?;
    fs::write(folder.path().join(ROOT), ROOT_SOURCE)?;
    let work = Directory::open(folder.path())?;
    let kit = crate::kit::default_kit()?;
    let input = DocumentProposal {
        target: ROOT.to_owned(),
        quote: "Vigía".to_owned(),
        replacement: "Custodia".to_owned(),
        rationale: "Lo dice el capítulo.".to_owned(),
        field: Some("x-vivarium-role".to_owned()),
    };
    let proposal = proposal(&work, &kit.kit, &kit.root_types, input)?;
    let mut conversation = root_conversation(&proposal);
    let mut store = Store::default();
    let mut file = super::super::file(&work, ID)?;
    let id = proposal.id.clone();
    let mut decision = DocumentDecision {
        work: &work,
        kit: &kit.kit,
        types: &kit.root_types,
        store: &mut store,
    };
    decision.decide(
        &mut conversation,
        &mut file,
        &id,
        accept(proposal, "Custodia"),
        AT.to_owned(),
    )?;
    assert_eq!(
        source(&work, ROOT)?,
        "---\ntype: Character\ntitle: Nora\nx-vivarium-role: \"Custodia\"\nverified: { by: \"human:author\", at: \"2026-12-10\" }\n---\n\nNora miró el agua.\n"
    );
    Ok(())
}

/// Two cards of one reply on the same document: accepting the first changes it, and the second still stands
/// when its words say which passage they are. Too few words do not.
#[test]
fn two_changes_of_one_document_can_both_be_accepted() -> Test {
    let body = "La salida es hoy.\n\nEl faro se apaga por la noche.\n\nHay luna.\n";
    let folder = tempfile::tempdir()?;
    let header = "---\ntype: Outline\ntitle: Escaleta\n---\n\n";
    fs::write(folder.path().join(OUTLINE), format!("{header}{body}"))?;
    let work = Directory::open(folder.path())?;
    let kit = crate::kit::default_kit()?.kit;
    let changes = [
        ("La salida es hoy.", "La salida es el lunes."),
        ("El faro se apaga por la noche.", "El faro sigue encendido."),
        ("Hay luna.", "No hay luna."),
    ];
    let cards = changes.map(|(quote, replacement)| {
        let asked = DocumentProposal {
            target: OUTLINE.to_owned(),
            quote: quote.to_owned(),
            replacement: replacement.to_owned(),
            rationale: "Otro día.".to_owned(),
            field: None,
        };
        proposal(&work, &kit, &[], asked)
    });
    let mut store = Store::default();
    let mut decision = DocumentDecision {
        work: &work,
        kit: &kit,
        types: &[],
        store: &mut store,
    };
    for (at, (card, (_, replacement))) in cards.into_iter().zip(changes).enumerate() {
        let card = card?;
        let mut conversation = Conversation {
            model: None,
            pinned: false,
            version: 1,
            id: ID.to_owned(),
            title: "Escaleta".to_owned(),
            updated_at: AT.to_owned(),
            turns: vec![turn_with(card.clone())],
        };
        let mut file = super::super::file(&work, ID)?;
        let id = card.id.clone();
        let action = accept(card, replacement);
        let done = decision.decide(&mut conversation, &mut file, &id, action, AT.to_owned());
        assert_eq!(done.is_ok(), at < 2, "{replacement}: {done:?}");
    }
    assert_eq!(
        source(&work, OUTLINE)?,
        format!("{header}La salida es el lunes.\n\nEl faro sigue encendido.\n\nHay luna.\n")
    );
    Ok(())
}
