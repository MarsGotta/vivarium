use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::*;
use crate::store::texts_now;

type Test = Result<(), Box<dyn std::error::Error>>;

const PART: &str = "branches/ch-05/part-1.md";
const NORA: &str = "roots/characters/nora.md";
const NORA_TEXT: &str = "---\ntype: character\ntitle: Nora Vance\n---\nCuida el faro.\n";

/// A folder with a part and a root, watched since it was as `kept` says.
struct Folder {
    dir: tempfile::TempDir,
    watched: Watched,
}

impl Folder {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let work = Directory::open(&dir.path().canonicalize()?)?;
        let mut folder = Self {
            dir,
            watched: Watched::new("tidewater", work, None),
        };
        folder.put(PART, "---\ntype: Branch\n---\nLlovía.\n")?;
        folder.put(NORA, NORA_TEXT)?;
        folder.look();
        Ok(folder)
    }

    fn put(&self, path: &str, text: &str) -> std::io::Result<()> {
        let path = self.dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap_or(&path))?;
        fs::write(path, text)
    }

    fn look(&mut self) {
        let now = texts_now(&self.watched.work);
        if self.watched.is_new() {
            self.watched
                .begin(FirstLook { now, kept: None }, |_, _| false);
        } else {
            self.watched.compare(&now);
        }
    }

    /// What is told once the folder has been quiet.
    fn told(&mut self) -> Vec<(OutsideKind, String, Option<String>)> {
        self.look();
        self.watched.moved_at = self.watched.moved_at.and_then(|at| at.checked_sub(QUIET));
        let text = |path: PathBuf| path.to_string_lossy().into_owned();
        self.watched
            .settled(false)
            .into_iter()
            .map(|one| (one.kind, text(one.path), one.was.map(text)))
            .collect()
    }

    fn whole(&self, path: &str) -> PathBuf {
        self.watched.work.path().join(path)
    }
}

#[test]
fn a_text_that_says_something_else_is_told_once() -> Test {
    let mut folder = Folder::new()?;
    assert!(folder.told().is_empty());
    folder.put(PART, "---\ntype: Branch\n---\nDiluviaba.\n")?;
    assert_eq!(
        folder.told(),
        [(OutsideKind::Changed, PART.to_owned(), None)]
    );
    assert!(folder.told().is_empty());
    Ok(())
}

#[test]
fn several_changes_in_a_row_wait_for_the_last_and_for_the_author() -> Test {
    let mut folder = Folder::new()?;
    folder.put(PART, "Uno.\n")?;
    folder.look();
    assert!(folder.watched.settled(false).is_empty());
    folder.watched.moved_at = Instant::now().checked_sub(QUIET);
    assert!(folder.watched.settled(true).is_empty());
    folder.put(PART, "---\ntype: Branch\n---\nLlovía.\n")?;
    assert!(folder.told().is_empty(), "it is as it was before them");
    Ok(())
}

#[test]
fn what_vivarium_wrote_moved_or_took_away_is_not_told() -> Test {
    let mut folder = Folder::new()?;
    let written = "---\ntype: Branch\n---\nEscampó.\n";
    folder.put(PART, written)?;
    let archived = "branches/archive/part-1.md";
    fs::create_dir_all(folder.whole("branches/archive"))?;
    fs::rename(folder.whole(PART), folder.whole(archived))?;
    fs::remove_file(folder.whole(NORA))?;
    folder.watched.did(vec![
        Own::Wrote(folder.whole(PART), written.into()),
        Own::Moved(folder.whole(PART), folder.whole(archived)),
        Own::Gone(folder.whole(NORA)),
    ]);
    assert!(folder.told().is_empty());
    Ok(())
}

#[test]
fn a_new_text_and_a_missing_one_are_told_apart() -> Test {
    let mut folder = Folder::new()?;
    folder.put(
        "branches/ch-05/part-2.md",
        "---\ntype: Branch\n---\nOtra.\n",
    )?;
    fs::remove_file(folder.whole(NORA))?;
    assert_eq!(
        folder.told(),
        [
            (
                OutsideKind::New,
                "branches/ch-05/part-2.md".to_owned(),
                None
            ),
            (OutsideKind::Missing, NORA.to_owned(), None),
        ]
    );
    Ok(())
}

#[test]
fn the_same_text_with_another_name_is_the_same_text() -> Test {
    let mut folder = Folder::new()?;
    let renamed = "roots/characters/nora-vance.md";
    fs::rename(folder.whole(NORA), folder.whole(renamed))?;
    assert_eq!(
        folder.told(),
        [(
            OutsideKind::Renamed,
            renamed.to_owned(),
            Some(NORA.to_owned())
        )]
    );
    Ok(())
}

/// Of two alike that went, nobody can say which one came back: the comments of one never go to the other.
#[test]
fn a_text_that_could_be_either_of_two_that_went_is_told_as_new() -> Test {
    let mut folder = Folder::new()?;
    let text = "---\ntype: Branch\n---\nIgual.\n";
    folder.put("branches/a.md", text)?;
    folder.put("branches/b.md", text)?;
    folder.told();
    fs::remove_file(folder.whole("branches/a.md"))?;
    fs::rename(folder.whole("branches/b.md"), folder.whole("branches/c.md"))?;
    let mut told = folder.told();
    told.sort_by(|left, right| left.1.cmp(&right.1));
    assert_eq!(
        told,
        [
            (OutsideKind::Missing, "branches/a.md".to_owned(), None),
            (OutsideKind::Missing, "branches/b.md".to_owned(), None),
            (OutsideKind::New, "branches/c.md".to_owned(), None),
        ]
    );
    Ok(())
}

#[test]
fn a_root_renamed_and_edited_is_known_by_its_title() -> Test {
    let mut folder = Folder::new()?;
    let renamed = "roots/characters/nora-vance.md";
    fs::remove_file(folder.whole(NORA))?;
    folder.put(renamed, &NORA_TEXT.replace("el faro", "la lonja"))?;
    folder.put("roots/characters/theo.md", "---\ntype: character\n---\n")?;
    let told = folder.told();
    assert_eq!(told.len(), 2, "{told:?}");
    assert_eq!(
        told[0],
        (
            OutsideKind::Renamed,
            renamed.to_owned(),
            Some(NORA.to_owned())
        )
    );
    Ok(())
}

#[test]
fn a_text_left_half_written_keeps_its_last_good_one() -> Test {
    let mut folder = Folder::new()?;
    let half = "---\ntype: char";
    folder.put(NORA, half)?;
    let good = |folder: &Folder, now: &str| {
        folder
            .watched
            .good_text(Path::new(NORA), now.as_bytes())
            .map(<[u8]>::to_vec)
    };
    assert_eq!(good(&folder, half), Some(NORA_TEXT.into()), "at once");
    assert_eq!(
        folder.told(),
        [(OutsideKind::Unreadable, NORA.to_owned(), None)]
    );
    assert_eq!(good(&folder, half), Some(NORA_TEXT.into()), "and after");
    folder.put(NORA, NORA_TEXT)?;
    folder.look();
    assert!(folder.watched.unreadable().is_empty());
    Ok(())
}

#[test]
fn a_header_may_be_taken_away_on_purpose() {
    let good = Some(NORA_TEXT.as_bytes());
    assert!(readable(b"Cuida el faro.\n", good));
    assert!(!readable(b"", good));
    assert!(!readable(b"---\ntype: char", good));
    assert!(!readable(b"---\ntitle: [Nora\n---\nCuida el faro.\n", good));
    assert!(!readable(&[0xff, 0xfe, 0x00], None));
    assert!(readable(
        b"---\n\nTras el corte.\n",
        Some(b"Llov\xc3\xada.\n")
    ));
}

#[test]
fn what_changed_while_vivarium_was_closed_is_told_at_the_first_look() -> Test {
    let folder = Folder::new()?;
    let kept = BTreeMap::from([
        (PathBuf::from(PART), b"Antes.\n".to_vec()),
        (PathBuf::from(NORA), NORA_TEXT.into()),
        (
            PathBuf::from("roots/places/faro.md"),
            b"El faro.\n".to_vec(),
        ),
    ]);
    let begun = |since: SystemTime, ours: bool| {
        let mut watched = Watched::new("tidewater", folder.watched.work.clone(), Some(since));
        let look = FirstLook {
            now: texts_now(&watched.work),
            kept: Some(kept.clone()),
        };
        watched.begin(look, |_, _| ours);
        watched.moved_at = watched.moved_at.and_then(|at| at.checked_sub(QUIET));
        let told = watched.settled(false);
        told.into_iter().map(|one| one.kind).collect::<Vec<_>>()
    };
    let long_ago = SystemTime::UNIX_EPOCH;
    assert_eq!(
        begun(long_ago, false),
        [OutsideKind::Changed, OutsideKind::Missing]
    );
    assert_eq!(begun(long_ago, true), [OutsideKind::Missing]);
    let later = SystemTime::now() + Duration::from_secs(60);
    assert!(begun(later, false).is_empty(), "Vivarium was here since");
    Ok(())
}

#[test]
fn of_two_changes_she_has_not_looked_at_the_first_text_counts() -> Test {
    let mut folder = Folder::new()?;
    for text in ["Uno.\n", "Dos.\n"] {
        folder.put(NORA, text)?;
        folder.look();
        folder.watched.moved_at = Instant::now().checked_sub(QUIET);
        for one in folder.watched.settled(false) {
            folder.watched.tell(&one);
        }
    }
    let before = folder.watched.before(Path::new(NORA)).cloned().flatten();
    assert_eq!(before, Some(NORA_TEXT.into()));
    folder.watched.seen();
    assert!(folder.watched.before(Path::new(NORA)).is_none());
    Ok(())
}
