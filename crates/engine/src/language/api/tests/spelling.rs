//! The check of the editor's paragraphs: the words are the space's, and the checker is the machine's.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::engine::Services;
use crate::language::{SpellingEdit, SpellingParagraph};
use crate::team::api::tests::tool_server::{Test, started};

#[test]
fn the_checker_is_asked_only_while_the_check_is_on() -> Test {
    let run = started()?;
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&asked);
    run.engine.hand_services(Services {
        speller: Some(Box::new(move |context, paragraphs| {
            counted.fetch_add(1, Ordering::SeqCst);
            Ok(paragraphs
                .iter()
                .map(|paragraph| context.result(paragraph, std::iter::once(0..3).collect()))
                .collect())
        })),
        ..Services::default()
    });
    let paragraph = || {
        vec![SpellingParagraph {
            id: "a".to_owned(),
            text: "vah bajado".to_owned(),
        }]
    };
    let on = run.engine.check_spelling(None, paragraph())?;
    assert_eq!(on.results[0].ranges.len(), 1);
    run.engine
        .spelling_settings(Some(SpellingEdit::Enable { enabled: false }))?;
    let off = run.engine.check_spelling(None, paragraph())?;
    assert!(!off.enabled && off.results[0].ranges.is_empty());
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    Ok(())
}
