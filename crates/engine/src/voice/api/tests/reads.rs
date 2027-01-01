//! What Tu voz costs: the files read by a full look at it and by a pause while the author writes in it.

use std::error::Error;
use std::fs;
use std::path::Path;

use crate::base::reads;
use crate::engine::Engine;
use crate::roots::api::tests::properties::{WORK, tidewater};
use crate::voice::payload::{TraitAt, VoiceAction, VoiceView};

type Test = Result<(), Box<dyn Error>>;

const KIND: &str = "narrative";
const PART: &str = "branches/ep3-harvest-festival/ch-05-iris/part-1.md";

/// A voice with a trait that shows a passage, a passage marked without a link and `gaps` gaps that count a cut.
fn write_voice(space: &Path, gaps: usize) -> std::io::Result<()> {
    let link = format!("../../{WORK}/{PART}");
    let current = format!(
        "---\ntype: Voice\nx-vivarium-voice: current\n---\n\n# Voz\n\n- **Frases cortas** En la tensión.\n\n  **Así suena**\n\n  > Llegas tarde\n  >\n  > — [Tidewater · Parte 1]({link})\n"
    );
    let ideal = "---\ntype: Voice\nx-vivarium-voice: ideal\n---\n\n# Voz ideal\n\n## Esto es\n\n> Nora la esperaba en la cocina\n\n*Tidewater · Parte 1 · 2026-12-01*\n";
    let distance: String = (0..gaps)
        .map(|gap| {
            format!("\n### Hueco {gap}\n\n> Iris dejó el ~~farol~~ junto a la verja\n\n*Tidewater · Parte 1 · 2026-12-01*\n")
        })
        .collect();
    for (role, text) in [("current", current.as_str()), ("ideal", ideal)] {
        fs::create_dir_all(space.join("voice").join(role))?;
        fs::write(space.join(format!("voice/{role}/{KIND}.md")), text)?;
    }
    fs::create_dir_all(space.join("voice/distance"))?;
    fs::write(
        space.join(format!("voice/distance/{KIND}.md")),
        format!("---\ntype: Voice\nx-vivarium-voice: distance\n---\n{distance}"),
    )
}

/// Marks the first trait as one to change, or takes the mark back.
fn mark(engine: &Engine, view: &VoiceView, change: bool) -> Result<VoiceView, Box<dyn Error>> {
    let kind = view.kinds.iter().find(|kind| kind.id == KIND);
    let item = kind.and_then(|kind| kind.items.first()).ok_or("no trait")?;
    let at = TraitAt {
        index: 0,
        stamp: item.stamp.clone(),
    };
    Ok(engine.change_voice(KIND, VoiceAction::MarkTrait { at, change })?)
}

/// What a view says of the works: where its passages are and how often each cut is.
fn found(view: &VoiceView) -> Result<(usize, Vec<u32>), Box<dyn Error>> {
    let kind = view.kinds.iter().find(|kind| kind.id == KIND);
    let kind = kind.ok_or("no kind")?;
    let examples = kind.items.iter().flat_map(|item| &item.examples);
    let placed = examples.filter(|example| example.at.is_some()).count()
        + kind.passages.iter().filter(|one| one.at.is_some()).count();
    let counts = kind.gaps.iter().filter_map(|gap| gap.frequency.as_ref());
    Ok((placed, counts.map(|frequency| frequency.count).collect()))
}

#[test]
fn a_full_look_reads_each_part_once_however_many_gaps_count_it() -> Test {
    let (space, engine, _) = tidewater()?;
    write_voice(space.path(), 5)?;

    let (view, cost) = reads::of(|| engine.voice());

    assert_eq!(found(&view?)?, (2, vec![1; 5]));
    // Twice for the tree and once for its words.
    assert!(cost.reads_of(PART) <= 3, "{} reads", cost.reads_of(PART));
    Ok(())
}

#[test]
fn a_pause_in_the_voice_reads_nothing_of_the_works() -> Test {
    let (space, engine, work) = tidewater()?;
    write_voice(space.path(), 5)?;
    let view = engine.voice()?;
    // The engine reads by the folder's real path, which on a Mac is not the one a temporary folder is named by.
    let work = work.canonicalize()?;

    let (changed, cost) = reads::of(|| mark(&engine, &view, true));

    assert_eq!(found(&changed?)?, found(&view)?);
    let of_works = cost.files.iter().filter(|file| file.starts_with(&work));
    assert_eq!(of_works.count(), 0, "{:?}", cost.files);
    assert!(cost.files.len() <= 40, "{} reads", cost.files.len());
    Ok(())
}

#[test]
fn a_part_that_changed_is_read_again_for_the_voice() -> Test {
    let (space, engine, work) = tidewater()?;
    write_voice(space.path(), 5)?;
    engine.voice()?;
    let part = work.join(PART);
    let text = fs::read_to_string(&part)?;
    fs::write(&part, text.replace("el farol", "el farol, el farol"))?;
    assert_eq!(found(&engine.voice()?)?.1, vec![2; 5]);
    Ok(())
}
