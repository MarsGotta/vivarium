//! The slips of the norm in a short text, fixed one at a time or all at once.

use super::*;

const SLIP_HEAD: &str =
    "---\ntype: Branch\nx-vivarium-level: texto\nstatus: draft\ntitle: Nada\n---\n\n";

const SLIP_BODY: &str = "Nora dijo \"vamos\" y se fue.\n\nLuego pensó \"nunca\" otra vez.\n";

/// A short text with two slips of the norm, open, and its path.
fn two_slips() -> Result<(tempfile::TempDir, Engine, String, String), Box<dyn Error>> {
    let (dir, engine, id) = created("short-prose", "single", "Nada", &[("Character", "Nora")])?;
    engine.open_work(&id)?;
    let file = engine.add_branch(&id, None, Some("texto"))?.id;
    fs::write(
        dir.path().join(&id).join(&file),
        format!("{SLIP_HEAD}{SLIP_BODY}"),
    )?;
    engine.open_work(&id)?;
    engine.open_branch(&id, &file)?;
    Ok((dir, engine, id, file))
}

#[test]
fn fixing_one_norm_slip_leaves_the_others_as_the_author_wrote_them() -> Test {
    let (dir, engine, id, file) = two_slips()?;
    let report = engine.check_norm(&id, &file)?;
    assert_eq!(report.slips.len(), 2, "{:?}", report.slips);
    engine.fix_norm(
        &id,
        &file,
        &report.revision,
        None,
        Some(&report.slips[1..=1]),
    )?;
    let written = fs::read_to_string(dir.path().join(&id).join(&file))?;
    let expected = SLIP_BODY.replace("\"nunca\"", "«nunca»");
    assert_eq!(written, format!("{SLIP_HEAD}{expected}"));
    Ok(())
}

const DASH_AND_QUOTES: &str = "-Vamos, dijo Nora.\n\nLuego pensó \"nunca\" otra vez.\n";

/// A text with a dash slip and a quotes slip, checked; and then the author turns the dash rule off in Settings.
type Changed = (tempfile::TempDir, Engine, String, String, NormReport);

fn after_a_rule_changed() -> Result<Changed, Box<dyn Error>> {
    let (dir, engine, id, file) = two_slips()?;
    fs::write(
        dir.path().join(&id).join(&file),
        format!("{SLIP_HEAD}{DASH_AND_QUOTES}"),
    )?;
    engine.open_work(&id)?;
    engine.open_branch(&id, &file)?;
    let report = engine.check_norm(&id, &file)?;
    assert_eq!(report.slips.len(), 2, "{:?}", report.slips);
    engine.spelling_settings(Some(SpellingEdit::NormRule {
        rule: NormKind::Dash,
        enabled: false,
    }))?;
    Ok((dir, engine, id, file, report))
}

#[test]
fn a_slip_is_found_by_what_it_is_when_a_rule_changed_since_the_check() -> Test {
    let (dir, engine, id, file, report) = after_a_rule_changed()?;
    // Its place in the list moved from 1 to 0; the quotes are still the slip fixed, and nothing else.
    engine.fix_norm(
        &id,
        &file,
        &report.revision,
        None,
        Some(&report.slips[1..=1]),
    )?;
    let written = fs::read_to_string(dir.path().join(&id).join(&file))?;
    assert_eq!(
        written,
        format!(
            "{SLIP_HEAD}{}",
            DASH_AND_QUOTES.replace("\"nunca\"", "«nunca»")
        )
    );
    Ok(())
}

#[test]
fn a_slip_that_is_no_longer_there_is_refused_and_no_other_is_fixed_in_its_place() -> Test {
    let (dir, engine, id, file, report) = after_a_rule_changed()?;
    let refused = engine.fix_norm(
        &id,
        &file,
        &report.revision,
        None,
        Some(&report.slips[0..=0]),
    );
    assert!(matches!(refused, Err(EngineError::ExternalEditConflict)));
    let written = fs::read_to_string(dir.path().join(&id).join(&file))?;
    assert_eq!(written, format!("{SLIP_HEAD}{DASH_AND_QUOTES}"));
    Ok(())
}

#[test]
fn the_slip_left_is_still_fixed_by_the_fix_of_them_all() -> Test {
    let (dir, engine, id, file) = two_slips()?;
    let first = engine.check_norm(&id, &file)?;
    engine.fix_norm(&id, &file, &first.revision, None, Some(&first.slips[1..=1]))?;
    let again = engine.check_norm(&id, &file)?;
    assert_eq!(again.slips.len(), 1);
    engine.fix_norm(&id, &file, &again.revision, None, None)?;
    let written = fs::read_to_string(dir.path().join(&id).join(&file))?;
    let all = SLIP_BODY
        .replace("\"nunca\"", "«nunca»")
        .replace("\"vamos\"", "«vamos»");
    assert_eq!(written, format!("{SLIP_HEAD}{all}"));
    Ok(())
}
