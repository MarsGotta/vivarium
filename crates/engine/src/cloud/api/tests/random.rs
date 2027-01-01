//! Two devices and a copy, and a long run drawn from a seed: writing, moving, archiving, deleting, answering and cutting turns.
//! Every word she writes is one of its own, and leaves only when she takes it out herself: at the end both devices hold the same,
//! and each word she did not take out is in a file or in a question she is asked.

use std::collections::{BTreeMap, BTreeSet};

use super::hostile::forged;
use super::*;
use crate::cloud::api::land::STEPS_LEFT;
use crate::cloud::payload::{CloudAnswer, CloudState};

const NOTES: &str = "tidewater/notes";

struct Run {
    remote: Remote,
    devices: [Device; 2],
    dice: u64,
    said: u32,
    /// The words that went into a note, not only into a name.
    written: BTreeSet<String>,
    /// The words she took out herself.
    taken_out: BTreeSet<String>,
    /// The files too big for any version, by device and path: whatever comes, they keep their bytes.
    kept_apart: BTreeMap<(usize, String), Vec<u8>>,
}

/// Every file under `root`, but for the hidden ones.
fn visible_files(root: &std::path::Path) -> Made<Vec<std::path::PathBuf>> {
    let (mut files, mut folders) = (Vec::new(), vec![root.to_path_buf()]);
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let kind = entry.file_type()?;
            if kind.is_dir() {
                folders.push(entry.path());
            } else if kind.is_file() {
                files.push(entry.path());
            }
        }
    }
    Ok(files)
}

impl Run {
    fn under(&mut self, sides: u64) -> u64 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 7;
        self.dice ^= self.dice << 17;
        self.dice % sides
    }

    fn word(&mut self) -> String {
        self.said += 1;
        format!("w{}x", self.said)
    }

    fn notes(&self, at: usize) -> Made<Vec<String>> {
        let mut found = Vec::new();
        for folder in [NOTES.to_owned(), format!("{NOTES}/archive")] {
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

    fn some_note(&mut self, at: usize) -> Made<Option<String>> {
        let notes = self.notes(at)?;
        let drawn = self.under(notes.len().max(1) as u64) as usize;
        Ok(notes.get(drawn).cloned())
    }

    /// One paragraph of a note says something else, or one more is added.
    fn write(&mut self, at: usize) -> Test {
        let word = self.word();
        self.written.insert(word.clone());
        let Some(path) = self.some_note(at)?.filter(|_| self.under(4) > 0) else {
            // One note in four is named as long as a disk takes, its last letter accented.
            let mut name = format!("n{}", self.said);
            if self.under(4) == 0 {
                name.push_str(&"-".repeat(255 - name.len() - "\u{e9}.md".len()));
                name.push('\u{e9}');
            }
            let path = format!("{NOTES}/{name}.md");
            return self.devices[at].write(&path, &format!("{word}.\n"));
        };
        let text = self.devices[at].read(&path)?;
        let mut paragraphs: Vec<String> =
            text.trim_end().split("\n\n").map(str::to_owned).collect();
        let drawn = self.under(paragraphs.len() as u64 + 1) as usize;
        match paragraphs.get_mut(drawn) {
            Some(paragraph) => {
                self.taken_out.extend(words(paragraph));
                *paragraph = format!("{word}.");
            }
            None => paragraphs.push(format!("{word}.")),
        }
        self.devices[at].write(&path, &format!("{}\n", paragraphs.join("\n\n")))
    }

    fn relocate(&mut self, at: usize, folder: &str) -> Test {
        let Some(path) = self.some_note(at)? else {
            return Ok(());
        };
        let name = match folder {
            NOTES => format!("m{}.md", self.word()),
            _ => path.rsplit('/').next().unwrap_or("kept.md").to_owned(),
        };
        let root = &self.devices[at].root;
        fs::create_dir_all(root.join(folder))?;
        let to = root.join(folder).join(name);
        if !to.exists() {
            fs::rename(root.join(path), to)?;
        }
        Ok(())
    }

    fn delete(&mut self, at: usize) -> Test {
        if let Some(path) = self.some_note(at)? {
            self.taken_out.extend(words(&self.devices[at].read(&path)?));
            fs::remove_file(self.devices[at].root.join(path))?;
        }
        Ok(())
    }

    /// What the versions a question names say, as this device's git holds them.
    fn asked_about(&self, at: usize, id: &str) -> Made<BTreeSet<String>> {
        let device = &self.devices[at];
        let file = device.read(&format!(".vivarium/questions/{id}.json"))?;
        let question: serde_json::Value = serde_json::from_str(&file)?;
        let mut said = BTreeSet::new();
        for side in ["ours", "theirs"] {
            if let Some(version) = question[side].as_str() {
                said.extend(words(&git(&device.root, &["cat-file", "blob", version])?));
            }
        }
        Ok(said)
    }

    /// The words of every text of the space, wherever it has ended up.
    fn held(&self, at: usize) -> Made<BTreeSet<String>> {
        let mut said = BTreeSet::new();
        for path in visible_files(&self.devices[at].root)? {
            said.extend(words(&String::from_utf8_lossy(&fs::read(path)?)));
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
        ];
        let answer = answers[self.under(4) as usize];
        let named = self.asked_about(at, &question.id)?;
        let file = self.devices[at].root.join(&question.path);
        let before = fs::read_to_string(&file).map_or_else(|_| Vec::new(), |text| words(&text));
        let engine = &self.devices[at].engine;
        // One that is no answer to this question is refused and changes nothing.
        if engine.answer_cloud_question(&question.id, answer).is_ok() {
            // A file she removes goes with everything it holds by then.
            if !file.exists() {
                self.taken_out.extend(before);
            }
            let held = self.held(at)?;
            self.taken_out.extend(named.difference(&held).cloned());
        }
        Ok(())
    }

    /// A file in no version on one device, or a plain one on the other at the same path.
    fn apart(&mut self, at: usize) -> Test {
        let path = format!("tidewater/aside/a{}.md", self.under(3));
        let file = self.devices[at].root.join(&path);
        fs::create_dir_all(file.parent().ok_or("no parent")?)?;
        self.said += 1;
        if self.under(2) == 0 {
            let mut bytes = vec![b'k'; 70 * 1024];
            bytes.extend(self.said.to_string().bytes());
            fs::write(file, &bytes)?;
            self.kept_apart.insert((at, path), bytes);
        } else {
            self.kept_apart.remove(&(at, path));
            fs::write(file, format!("Aside {}.\n", self.said))?;
        }
        Ok(())
    }

    /// Somebody who writes to the copy asks about a note by a way that is not its name.
    fn forge(&mut self) -> Test {
        let at = self.remote.0.path();
        let listed = git(at, &["ls-tree", "-r", "main", "--", NOTES])?;
        let held: Vec<(&str, &str)> = listed
            .lines()
            .filter_map(|line| Some((line.split_whitespace().nth(2)?, line.split_once('\t')?.1)))
            .collect();
        if held.len() < 2 {
            return Ok(());
        }
        let drawn = self.under(held.len() as u64) as usize;
        let (ours, path) = held[drawn];
        let (theirs, _) = held[(drawn + 1) % held.len()];
        let (folder, name) = path.rsplit_once('/').ok_or("no folder")?;
        let asked = match self.under(3) {
            0 => format!("{folder}/{}", name.to_uppercase()),
            1 => format!("tidewater/linked/{name}"),
            _ => format!("{path}/below.md"),
        };
        forged(&self.remote, &asked, ours, theirs)
    }

    /// Nobody touched the folder between two turns: the second one is not refused.
    fn settles(&self, at: usize) {
        self.devices[at].catch_up();
        if self.devices[at].state() != CloudState::UpToDate {
            self.devices[at].catch_up();
        }
        let status = self.devices[at].status();
        assert_eq!(status.state, CloudState::UpToDate, "{status:?}");
    }

    fn step(&mut self) -> Test {
        let at = self.under(2) as usize;
        match self.under(14) {
            0..=3 => self.write(at),
            4 => self.relocate(at, NOTES),
            5 => self.relocate(at, &format!("{NOTES}/archive")),
            6 => self.delete(at),
            7 => self.answer(at),
            12 => self.apart(at),
            13 => self.forge(),
            8 => {
                STEPS_LEFT.set(Some(self.under(4) as u32));
                self.devices[at].catch_up();
                STEPS_LEFT.set(None);
                Ok(())
            }
            _ => {
                self.settles(at);
                Ok(())
            }
        }
    }

    /// Both catch up until neither has anything left to say, and are then the same, with nothing missing.
    fn ends(&self, seed: u64) -> Test {
        self.settled(seed);
        self.agree(seed)?;
        self.nothing_is_missing(seed)
    }

    fn settled(&self, seed: u64) {
        for _ in 0..3 {
            self.devices.iter().for_each(Device::catch_up);
        }
        for device in &self.devices {
            let status = device.status();
            let name = &device.name;
            assert_eq!(
                status.state,
                CloudState::UpToDate,
                "seed {seed}: {name} {status:?}"
            );
        }
    }

    fn agree(&self, seed: u64) -> Test {
        let [first, second] = [0, 1].map(|at| self.notes(at));
        let (first, second) = (first?, second?);
        assert_eq!(first, second, "seed {seed}");
        for path in &first {
            let [one, other] = [0, 1].map(|at| self.devices[at].read(path));
            assert_eq!(one?, other?, "seed {seed}: {path}");
        }
        for ((at, path), bytes) in &self.kept_apart {
            let there = fs::read(self.devices[*at].root.join(path))?;
            assert_eq!(&there, bytes, "seed {seed}: {path} of {at}");
        }
        Ok(())
    }

    fn nothing_is_missing(&self, seed: u64) -> Test {
        let mut kept = self.held(0)?;
        for question in self.devices[0].status().questions {
            kept.extend(self.asked_about(0, &question.id)?);
        }
        let missing: Vec<&String> = self
            .written
            .iter()
            .filter(|word| !kept.contains(*word) && !self.taken_out.contains(*word))
            .filter(|word| self.was_in_a_version(word))
            .collect();
        assert!(missing.is_empty(), "seed {seed}: {missing:?} are nowhere");
        Ok(())
    }

    fn was_in_a_version(&self, word: &str) -> bool {
        self.devices.iter().any(|device| {
            let found = git(&device.root, &["log", "--all", "--format=%H", "-S", word]);
            found.is_ok_and(|found| !found.trim().is_empty())
        })
    }
}

fn words(text: &str) -> Vec<String> {
    text.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| word.starts_with('w') && word.ends_with('x'))
        .map(str::to_owned)
        .collect()
}

fn run(seed: u64, steps: usize) -> Test {
    let (remote, mac, phone) = pair()?;
    std::os::unix::fs::symlink("notes", mac.root.join("tidewater/linked"))?;
    let mut run = Run {
        remote,
        devices: [mac, phone],
        dice: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
        said: 0,
        written: BTreeSet::new(),
        kept_apart: BTreeMap::new(),
        taken_out: BTreeSet::new(),
    };
    for _ in 0..steps {
        run.step()?;
    }
    run.ends(seed)
}

#[test]
fn e132_two_devices_drawn_from_a_seed_end_the_same_with_nothing_of_hers_missing() -> Test {
    run(27, 60)
}

#[test]
#[ignore = "the long run"]
fn e132_two_devices_over_two_thousand_steps_end_the_same_with_nothing_of_hers_missing() -> Test {
    // Each seed has its own folders: five at a time.
    let seeds: Vec<u64> = (1..=10).collect();
    for some in seeds.chunks(5) {
        let ran = std::thread::scope(|scope| {
            let runs: Vec<_> = some
                .iter()
                .map(|seed| scope.spawn(move || run(*seed, 200).map_err(|e| e.to_string())))
                .collect();
            runs.into_iter()
                .try_for_each(|run| run.join().map_err(|_| "a seed failed, as said above")?)
        });
        ran?;
    }
    Ok(())
}
