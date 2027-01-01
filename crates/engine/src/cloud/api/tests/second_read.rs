//! A second read of the copy, by somebody who did not build it. Each test is named by its finding and fails while it stands.

use std::time::{Duration, Instant};

use super::*;
use crate::base::error::EngineError;
use crate::cloud::payload::CloudAnswer;
use crate::engine::Engine;
use crate::text::payload::{BlockEdit, Run};
use crate::tree::payload::BranchMove;
use crate::writing::comments::{CommentAction, CommentRange};

const PART_TWO: &str = "tidewater/branches/part-2.md";

/// Two devices whose part is one the tree shows, so that it can be opened, commented on and deleted from the app.
fn a_tree_with_a_part() -> Made<(Remote, Device, Device)> {
    let (remote, mac, phone) = pair()?;
    mac.change(
        PART,
        "type: part\n",
        "type: Branch\nx-vivarium-level: part\n",
    )?;
    mac.catch_up();
    phone.catch_up();
    phone
        .engine
        .branch_versions("tidewater", "branches/part-1.md")?;
    Ok((remote, mac, phone))
}

/// The two answers to a passage changed on both, with the question already on both devices.
fn asked_on_both() -> Made<(Remote, Device, Device)> {
    let (remote, mac, phone) = same_passage()?;
    phone.catch_up();
    assert_eq!(mac.status().questions.len(), 1);
    assert_eq!(phone.status().questions.len(), 1);
    Ok((remote, mac, phone))
}

fn settle(devices: &[&Device]) {
    for _ in 0..3 {
        devices.iter().for_each(|device| device.catch_up());
    }
}

/// F1. Another program, or her own editor, writes a file after the join looked at it and before the join writes it.
/// The join writes over it and records its own bytes: the words are in no file and in no version.
fn many_notes() -> Made<(Remote, Device, Device)> {
    let (remote, mac, phone) = pair()?;
    for number in 0..200 {
        mac.write(&note(number), "Before.\n")?;
    }
    mac.catch_up();
    phone.catch_up();
    for number in 0..200 {
        phone.write(&note(number), "From the iPhone.\n")?;
    }
    phone.catch_up();
    Ok((remote, mac, phone))
}

fn note(number: u32) -> String {
    format!("tidewater/notebook/notes/n{number:03}.md")
}

/// Waits until the landing has written its first note, which is after it looked at all of them.
fn landing_started(first: &Path) -> bool {
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(60) {
        if fs::read_to_string(first).is_ok_and(|text| text.contains("iPhone")) {
            return true;
        }
        std::thread::sleep(Duration::from_micros(200));
    }
    false
}

#[test]
fn f1_a_save_in_the_middle_of_a_landing_is_written_over_and_is_nowhere() -> Test {
    let (_remote, mac, _phone) = many_notes()?;
    let (first, last) = (mac.root.join(note(0)), mac.root.join(note(199)));
    let other_program = {
        let last = last.clone();
        std::thread::spawn(move || {
            let started = landing_started(&first);
            let saved = fs::write(&last, "Nora saved this elsewhere.\n");
            started && saved.is_ok()
        })
    };
    mac.catch_up();
    assert!(
        other_program
            .join()
            .map_err(|_| "the other program failed")?
    );
    mac.catch_up();
    let in_file = fs::read_to_string(&last)?.contains("saved this elsewhere");
    let found = git(
        &mac.root,
        &["log", "--all", "--format=%H", "-S", "saved this elsewhere"],
    )?;
    let asked = mac.status().questions.len();
    assert!(
        in_file || !found.trim().is_empty(),
        "her words are in no file and no version (questions: {asked}, file: {:?})",
        fs::read_to_string(&last)?
    );
    Ok(())
}

/// F2. A tree she sends to the Trash on one device, while another adds a text to it: the text lands in a folder that
/// is no tree any more. Nothing shows it and nothing asks.
#[test]
fn f2_a_text_added_to_a_tree_deleted_elsewhere_is_shown_nowhere() -> Test {
    let (_remote, mac, phone) = pair()?;
    phone.write(PART_TWO, "---\ntype: part\n---\n\nTheo rowed out alone.\n")?;
    trash(&mac)?;
    mac.catch_up();
    settle(&[&phone, &mac]);
    for device in [&mac, &phone] {
        let there = device.root.join(PART_TWO).exists();
        let tree = device.root.join("tidewater/index.md").exists();
        let asked = !device.status().questions.is_empty();
        assert!(
            !there || tree || asked,
            "{}: her new text is in a folder that is no tree, and nothing asks ({:?})",
            device.name,
            device.status().state
        );
    }
    Ok(())
}

/// A private note on «came» in the part, as the app writes one.
fn comment_on_the_part(device: &Device) -> Test {
    let view = device
        .engine
        .open_branch("tidewater", "branches/part-1.md")?;
    device.engine.comment_action(
        "tidewater",
        "branches/part-1.md",
        &view.revision,
        CommentAction::Note {
            id: "dbe172ff-504d-4612-9b67-a0d62cd45b02".to_owned(),
            ranges: vec![CommentRange {
                block_id: "b0".to_owned(),
                start: 9,
                end: 13,
            }],
            text: "Iris would never say this.".to_owned(),
        },
    )?;
    Ok(())
}

/// F3. A comment written on a part that another device deletes: the part goes, the comment stays in a hidden file that
/// no screen reads, and nothing asks.
#[test]
fn f3_a_comment_on_a_part_deleted_elsewhere_is_shown_nowhere() -> Test {
    let (_remote, mac, phone) = a_tree_with_a_part()?;
    comment_on_the_part(&phone)?;
    mac.engine
        .delete_branch("tidewater", "branches/part-1.md")?;
    mac.catch_up();
    settle(&[&phone, &mac]);
    let leaves = "tidewater/.vivarium/leaves/branches/part-1.md.json";
    for device in [&mac, &phone] {
        let kept = device
            .read(leaves)
            .is_ok_and(|told| told.contains("Iris would never"));
        let part = device.root.join(PART).exists();
        let asked = !device.status().questions.is_empty();
        assert!(
            !kept || part || asked,
            "{}: her comment is on a part that is gone, and nothing asks",
            device.name
        );
    }
    Ok(())
}

/// F4. «Keep this one» writes nothing, so the answer of the other device always wins, even when hers came later and
/// joined later. No question and no notice.
#[test]
fn f4_a_later_answer_that_keeps_her_text_loses_to_an_earlier_one() -> Test {
    let (_remote, mac, phone) = asked_on_both()?;
    // First on the iPhone: its own text.
    let id = phone.only_question()?.id;
    phone.engine.answer_cloud_question(&id, CloudAnswer::Mine)?;
    phone.catch_up();
    // Later on the Mac, before it has heard: the Mac's own text.
    let id = mac.only_question()?.id;
    mac.engine.answer_cloud_question(&id, CloudAnswer::Mine)?;
    settle(&[&mac, &phone]);
    let now = mac.read(PART)?;
    let asked = !mac.status().questions.is_empty();
    assert!(
        now.contains("slept") || asked,
        "she chose the Mac's text last, and reads the other with no question: {now}"
    );
    Ok(())
}

fn deleted_and_asked() -> Made<(Remote, Device, Device)> {
    let (remote, mac, phone) = a_tree_with_a_part()?;
    phone
        .engine
        .delete_branch("tidewater", "branches/part-1.md")?;
    phone.catch_up();
    mac.change(PART, "The lamp stayed off.", "Theo lit the lamp.")?;
    mac.catch_up();
    phone.catch_up();
    assert_eq!(mac.status().questions.len(), 1);
    assert_eq!(phone.status().questions.len(), 1);
    Ok((remote, mac, phone))
}

/// F5. «Quedármela» on one device and «Eliminar» on another: the deletion wins whenever it was said, and she is told
/// nothing.
#[test]
fn f5_keeping_a_text_loses_to_an_earlier_removal_of_it() -> Test {
    let (_remote, mac, phone) = deleted_and_asked()?;
    let id = phone.only_question()?.id;
    phone
        .engine
        .answer_cloud_question(&id, CloudAnswer::Remove)?;
    phone.catch_up();
    let id = mac.only_question()?.id;
    mac.engine.answer_cloud_question(&id, CloudAnswer::Keep)?;
    settle(&[&mac, &phone]);
    let asked = !mac.status().questions.is_empty();
    assert!(
        mac.root.join(PART).exists() || asked,
        "she chose to keep it, later, and it is gone with no question"
    );
    Ok(())
}

/// F6. After «Eliminar», the words are in git on every device and in no «Versiones»: there is no part to open them
/// from, and only trees can be recovered.
#[test]
fn f6_what_she_removed_in_a_question_has_no_versions_to_open() -> Test {
    let (_remote, mac, phone) = deleted_and_asked()?;
    let id = phone.only_question()?.id;
    phone
        .engine
        .answer_cloud_question(&id, CloudAnswer::Remove)?;
    settle(&[&phone, &mac]);
    for device in [&mac, &phone] {
        let kept = git(
            &device.root,
            &["log", "--all", "--format=%H", "-S", "Theo lit"],
        )?;
        assert!(!kept.trim().is_empty(), "{}: not even in git", device.name);
        let listed: Vec<(String, String)> = device
            .engine
            .cloud_changes()?
            .into_iter()
            .flat_map(|day| day.changes)
            .flat_map(|change| {
                let id = change.id.clone();
                change
                    .files
                    .into_iter()
                    .map(move |file| (id.clone(), file.path))
            })
            .filter(|(_, path)| path == PART)
            .collect();
        let shown = listed.iter().any(|(id, path)| {
            let detail = device.engine.cloud_change(id, path);
            detail.is_ok_and(|detail| {
                detail.after.is_none()
                    && detail.before.is_some_and(|text| text.contains("Theo lit"))
            })
        });
        eprintln!("{}: shown in «Últimos cambios»: {shown}", device.name);
        let listed = device
            .engine
            .branch_versions("tidewater", "branches/part-1.md");
        assert!(listed.is_ok(), "{}: no Versiones: {listed:?}", device.name);
    }
    Ok(())
}

/// F7. «Dejar las dos» for a property changed on both devices leaves only one of the two values.
#[test]
fn f7_keeping_both_of_a_property_keeps_one() -> Test {
    let (_remote, mac, phone) = pair()?;
    phone.change(NORA, "value: blue", "value: green")?;
    phone.catch_up();
    mac.change(NORA, "value: blue", "value: red")?;
    mac.catch_up();
    // A property holds one value: «Dejar las dos» is not offered, and answering it takes neither.
    let question = mac.only_question()?;
    assert!(
        !question.both,
        "both is offered for one value: {question:?}"
    );
    let answered = mac
        .engine
        .answer_cloud_question(&question.id, CloudAnswer::Both);
    assert!(answered.is_err(), "{answered:?}");
    settle(&[&mac, &phone]);
    assert_eq!(mac.status().questions.len(), 1);
    Ok(())
}

/// Her editor saving a line in the open part as soon as a landing has started.
fn types_while_it_lands(
    engine: Engine,
    first: PathBuf,
    revision: String,
) -> std::thread::JoinHandle<(bool, Result<(), EngineError>)> {
    std::thread::spawn(move || {
        let started = landing_started(&first);
        let edits = vec![BlockEdit::Paragraph {
            id: Some("b0".to_owned()),
            runs: vec![Run {
                text: "Theo typed this while it landed.".to_owned(),
                bold: false,
                italic: false,
                strike: false,
                code: false,
                link: None,
            }],
        }];
        let saved = engine.save_branch(
            "tidewater",
            "branches/part-1.md",
            edits,
            &revision,
            false,
            None,
        );
        (started, saved.map(|_| ()))
    })
}

fn what_was_typed_is_there(mac: &Device) -> Test {
    let now = mac.read(PART)?;
    let asked = !mac.status().questions.is_empty();
    let in_git = git(
        &mac.root,
        &["log", "--all", "--format=%H", "-S", "Theo typed"],
    )?;
    assert!(
        now.contains("Theo typed this") || asked,
        "the editor was told it was saved, and the part no longer says it (in git: {}): {now}",
        !in_git.trim().is_empty()
    );
    Ok(())
}

/// F1b. The same window with her own editor: she types in the open part while the join writes other files.
#[test]
fn f1b_what_the_editor_saves_in_the_middle_of_a_landing_is_written_over() -> Test {
    let (_remote, mac, phone) = a_tree_with_a_part()?;
    let filler = |number: u32| format!("tidewater/aaa/n{number:03}.md");
    for number in 0..200 {
        mac.write(&filler(number), "Before.\n")?;
    }
    mac.catch_up();
    phone.catch_up();
    for number in 0..200 {
        phone.write(&filler(number), "From the iPhone.\n")?;
    }
    phone.change(PART, "The lamp stayed off.", "The lamp came on.")?;
    phone.catch_up();
    let view = mac.engine.open_branch("tidewater", "branches/part-1.md")?;
    let (engine, first) = (mac.engine.clone(), mac.root.join(filler(0)));
    let typing = types_while_it_lands(engine, first, view.revision);
    mac.catch_up();
    let (started, saved) = typing.join().map_err(|_| "the editor failed")?;
    assert!(started);
    // A save that was refused would leave her words in the editor: only one that was taken counts.
    saved?;
    mac.catch_up();
    what_was_typed_is_there(&mac)
}

/// F3b. The same with a part she only moves: its text follows, the comment written meanwhile does not.
#[test]
fn f3b_a_comment_on_a_part_moved_elsewhere_stays_at_the_old_place() -> Test {
    let (_remote, mac, phone) = a_tree_with_a_part()?;
    mac.write(
        PART_TWO,
        "---\ntype: Branch\nx-vivarium-level: part\n---\n\nTheo rowed out.\n",
    )?;
    mac.catch_up();
    phone.catch_up();
    comment_on_the_part(&phone)?;
    let moved = mac.engine.move_branch(
        "tidewater",
        "branches/part-1.md",
        &BranchMove::Into {
            target: "branches/part-2.md".to_owned(),
        },
    )?;
    assert_ne!(moved.id, "branches/part-1.md", "the part did not move");
    mac.catch_up();
    settle(&[&phone, &mac]);
    let beside = format!("tidewater/.vivarium/leaves/{}.json", moved.id);
    for device in [&mac, &phone] {
        assert!(device.root.join("tidewater").join(&moved.id).exists());
        let followed = device
            .read(&beside)
            .is_ok_and(|told| told.contains("Iris would never"));
        assert!(
            followed,
            "{}: the part is at {} and her comment is not with it",
            device.name, moved.id
        );
    }
    Ok(())
}

/// Three devices, drawn from a seed: writing, moving, deleting, every answer (removing too), turns and cut landings.
/// Each paragraph is a word of its own. At the end the three hold the same notes, all are «Al día», and every word she
/// did not take out herself is in a file or in a question.
mod three_devices {
    use std::collections::BTreeSet;

    use super::*;
    use crate::cloud::api::land::STEPS_LEFT;
    use crate::cloud::payload::{CloudAnswer, CloudState, CloudStatus};

    const NOTES: &str = "tidewater/notebook/notes";

    struct Run {
        devices: Vec<Device>,
        dice: u64,
        said: u32,
        written: BTreeSet<String>,
        taken_out: BTreeSet<String>,
    }

    fn words(text: &str) -> Vec<String> {
        text.split(|ch: char| !ch.is_ascii_alphanumeric())
            .filter(|word| word.len() > 2 && word.starts_with('w') && word.ends_with('x'))
            .map(str::to_owned)
            .collect()
    }

    impl Run {
        fn under(&mut self, sides: u64) -> u64 {
            self.dice ^= self.dice << 13;
            self.dice ^= self.dice >> 7;
            self.dice ^= self.dice << 17;
            self.dice % sides
        }

        fn notes(&self, at: usize) -> Made<Vec<String>> {
            let mut found = Vec::new();
            for folder in [NOTES.to_owned(), format!("{NOTES}/kept")] {
                let Ok(entries) = fs::read_dir(self.devices[at].root.join(&folder)) else {
                    continue;
                };
                for entry in entries {
                    let entry = entry?;
                    if entry.file_type()?.is_file() {
                        let name = entry.file_name().to_string_lossy().into_owned();
                        found.push(format!("{folder}/{name}"));
                    }
                }
            }
            found.sort();
            Ok(found)
        }

        fn some(&mut self, at: usize) -> Made<Option<String>> {
            let notes = self.notes(at)?;
            let drawn = self.under(notes.len().max(1) as u64) as usize;
            Ok(notes.get(drawn).cloned())
        }

        fn write_note(&mut self, at: usize) -> Test {
            self.said += 1;
            let word = format!("w{}x", self.said);
            self.written.insert(word.clone());
            let Some(path) = self.some(at)?.filter(|_| self.under(5) > 0) else {
                let path = format!("{NOTES}/n{}.md", self.under(6));
                if let Ok(there) = self.devices[at].read(&path) {
                    self.taken_out.extend(words(&there));
                }
                return self.devices[at].write(&path, &format!("{word}.\n"));
            };
            let text = self.devices[at].read(&path)?;
            let mut paragraphs: Vec<String> =
                text.trim_end().split("\n\n").map(str::to_owned).collect();
            let count = paragraphs.len();
            let drawn = self.under(count as u64 + 2) as usize;
            match paragraphs.get_mut(drawn) {
                Some(paragraph) => {
                    self.taken_out.extend(words(paragraph));
                    *paragraph = format!("{word}.");
                }
                None if drawn == count => paragraphs.push(format!("{word}.")),
                None => paragraphs.insert(0, format!("{word}.")),
            }
            self.devices[at].write(&path, &format!("{}\n", paragraphs.join("\n\n")))
        }

        fn relocate(&mut self, at: usize) -> Test {
            let Some(path) = self.some(at)? else {
                return Ok(());
            };
            let name = path.rsplit('/').next().unwrap_or("n.md");
            let folder = if path.contains("/kept/") {
                NOTES.to_owned()
            } else {
                format!("{NOTES}/kept")
            };
            let root = &self.devices[at].root;
            fs::create_dir_all(root.join(&folder))?;
            let to = root.join(&folder).join(name);
            if !to.exists() {
                fs::rename(root.join(&path), to)?;
            }
            Ok(())
        }

        fn delete(&mut self, at: usize) -> Test {
            if let Some(path) = self.some(at)? {
                self.taken_out.extend(words(&self.devices[at].read(&path)?));
                fs::remove_file(self.devices[at].root.join(path))?;
            }
            Ok(())
        }

        fn named(&self, at: usize, id: &str) -> Made<BTreeSet<String>> {
            let file = self.devices[at].read(&format!(".vivarium/questions/{id}.json"))?;
            let question: serde_json::Value = serde_json::from_str(&file)?;
            let mut said = BTreeSet::new();
            for side in ["ours", "theirs"] {
                if let Some(version) = question[side].as_str() {
                    let text = git(&self.devices[at].root, &["cat-file", "blob", version])?;
                    said.extend(words(&text));
                }
            }
            Ok(said)
        }

        fn held(&self, at: usize) -> Made<BTreeSet<String>> {
            let mut said = BTreeSet::new();
            for path in self.notes(at)? {
                said.extend(words(&self.devices[at].read(&path)?));
            }
            Ok(said)
        }

        fn answer(&mut self, at: usize) -> Test {
            let questions = self.devices[at].status().questions;
            if questions.is_empty() {
                return Ok(());
            }
            let question = &questions[self.under(questions.len() as u64) as usize];
            let answers = [
                CloudAnswer::Mine,
                CloudAnswer::Theirs,
                CloudAnswer::Both,
                CloudAnswer::Keep,
                CloudAnswer::Remove,
            ];
            let answer = answers[self.under(5) as usize];
            let named = self.named(at, &question.id)?;
            let file = self.devices[at].root.join(&question.path);
            let before = fs::read_to_string(&file).map_or_else(|_| Vec::new(), |t| words(&t));
            let engine = &self.devices[at].engine;
            if engine.answer_cloud_question(&question.id, answer).is_ok() {
                if !file.exists() {
                    self.taken_out.extend(before);
                }
                let held = self.held(at)?;
                self.taken_out.extend(named.difference(&held).cloned());
            }
            Ok(())
        }

        fn step(&mut self) -> Test {
            let at = self.under(3) as usize;
            match self.under(12) {
                0..=3 => self.write_note(at),
                4 => self.relocate(at),
                5 => self.delete(at),
                6 | 7 => self.answer(at),
                8 => {
                    STEPS_LEFT.set(Some(self.under(4) as u32));
                    self.devices[at].catch_up();
                    STEPS_LEFT.set(None);
                    Ok(())
                }
                _ => {
                    self.devices[at].catch_up();
                    Ok(())
                }
            }
        }

        /// The device is «Al día» and holds what the first one does.
        fn holds_the_same(&self, seed: u64, at: usize, first: &[String]) -> Made<CloudStatus> {
            let device = &self.devices[at];
            let status = device.status();
            assert_eq!(
                status.state,
                CloudState::UpToDate,
                "seed {seed}: {at} {status:?}"
            );
            assert_eq!(
                self.notes(at)?,
                first,
                "seed {seed}: {at} holds other files"
            );
            for path in first {
                let one = self.devices[0].read(path)?;
                assert_eq!(device.read(path)?, one, "seed {seed}: {at} {path}");
            }
            Ok(status)
        }

        fn ends(&self, seed: u64) -> Test {
            for _ in 0..4 {
                self.devices.iter().for_each(Device::catch_up);
            }
            let first = self.notes(0)?;
            for at in 0..self.devices.len() {
                let status = self.holds_the_same(seed, at, &first)?;
                let mut kept = self.held(at)?;
                for question in status.questions {
                    kept.extend(self.named(at, &question.id)?);
                }
                let missing: Vec<&String> = self
                    .written
                    .iter()
                    .filter(|word| !kept.contains(*word) && !self.taken_out.contains(*word))
                    .filter(|word| {
                        self.devices.iter().any(|device| {
                            let found =
                                git(&device.root, &["log", "--all", "--format=%H", "-S", word]);
                            found.is_ok_and(|found| !found.trim().is_empty())
                        })
                    })
                    .collect();
                assert!(
                    missing.is_empty(),
                    "seed {seed}: {at}: {missing:?} are nowhere"
                );
            }
            Ok(())
        }
    }

    fn run(seed: u64, steps: usize) -> Test {
        let (remote, mac, phone) = pair()?;
        let pad = Device::brought("iPad", &remote)?;
        let mut run = Run {
            devices: vec![mac, phone, pad],
            dice: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
            said: 0,
            written: BTreeSet::new(),
            taken_out: BTreeSet::new(),
        };
        for _ in 0..steps {
            run.step()?;
        }
        run.ends(seed)
    }

    /// Held on this code. Six minutes: run by hand.
    #[test]
    #[ignore = "the long run"]
    fn e132_three_devices_drawn_from_seeds() {
        let failed: Vec<String> = (1..=5)
            .filter_map(|seed| {
                let ran = std::panic::catch_unwind(|| run(seed, 60).map_err(|e| e.to_string()));
                eprintln!("seed {seed} done: {}", matches!(ran, Ok(Ok(()))));
                match ran {
                    Ok(Ok(())) => None,
                    Ok(Err(error)) => Some(format!("seed {seed}: {error}")),
                    Err(_) => Some(format!("seed {seed}: see above")),
                }
            })
            .collect();
        assert!(failed.is_empty(), "{failed:#?}");
    }
}

const LIST: &str = "tidewater/notebook/notes/list.md";
const OTHER: &str = "tidewater/notebook/notes/zz-later.md";

/// One file of hers that the Mac cannot write, changed on the phone: whatever becomes of it, what else the two write
/// still has to travel.
fn the_rest_travels(mac: &Device, phone: &Device) -> Test {
    phone.write(LIST, "Rope.\n\nLantern.\n")?;
    phone.write(OTHER, "Written on the iPhone.\n")?;
    phone.catch_up();
    mac.write("tidewater/notebook/notes/mine.md", "Written on the Mac.\n")?;
    settle(&[mac, phone]);
    let came = mac.read(OTHER).is_ok();
    let went = phone.read("tidewater/notebook/notes/mine.md").is_ok();
    assert!(
        came && went,
        "one file stops everything (came: {came}, went: {went}, the Mac says {:?})",
        mac.state()
    );
    Ok(())
}

fn a_list_on_both() -> Made<(Remote, Device, Device)> {
    let (remote, mac, phone) = pair()?;
    mac.write(LIST, "Rope.\n")?;
    mac.catch_up();
    phone.catch_up();
    Ok((remote, mac, phone))
}

/// F8. A file she locks in the Finder («Bloqueado») and changes on another device: every turn fails at it, and nothing
/// else comes or goes, on either side of the Mac.
#[test]
fn f8_a_file_locked_in_the_finder_stops_the_copy() -> Test {
    let (_remote, mac, phone) = a_list_on_both()?;
    let lock = |flag: &str| -> Test {
        let done = Command::new("chflags")
            .arg(flag)
            .arg(mac.root.join(LIST))
            .status()?;
        Ok(done.success().then_some(()).ok_or("chflags failed")?)
    };
    lock("uchg")?;
    let came_to = the_rest_travels(&mac, &phone);
    lock("nouchg")?;
    came_to
}

/// F9. A text she keeps elsewhere and links into its place: the link is left out and said, but the first change to
/// that text on another device is waited for, turn after turn, and nothing else comes or goes.
#[test]
fn f9_a_link_where_a_text_was_stops_the_copy() -> Test {
    let (_remote, mac, phone) = a_list_on_both()?;
    let elsewhere = tempfile::tempdir()?;
    let kept = elsewhere.path().join("list.md");
    fs::rename(mac.root.join(LIST), &kept)?;
    std::os::unix::fs::symlink(&kept, mac.root.join(LIST))?;
    mac.catch_up();
    the_rest_travels(&mac, &phone)
}
