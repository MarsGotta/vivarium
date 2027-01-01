//! What the work consults to write: the things of its material and the transcripts of its canon, each by its
//! title, what it says of itself, its lines and what the author wrote there. Only what the Markdown file
//! already holds: nothing is extracted, downloaded or sent for a search.

use std::fs;
use std::path::Path;

use vivarium_core::material::{self, Facts};
use vivarium_core::{Canon, CanonLine, canon_notes, markdown_prose, parse_canon, split, yaml_text};

use super::{Gathered, Parsed, Passage, Reading};
use crate::material::canon::{every_id, path_of};
use crate::search::work_search::Unread;
use crate::search::work_search::types::{SearchArea, SearchPlace, SearchSpot};
use crate::store::layout::MAX_FILE;

pub(super) fn read(reading: &Reading<'_>, gathered: &mut Gathered) {
    for id in every_id(&reading.work) {
        let Ok(file) = path_of(&id) else { continue };
        match parsed(reading, &id, &file) {
            Ok(parsed) => {
                if let Some(place) = parsed.place.clone() {
                    gathered.add(place, parsed);
                }
            }
            Err(Unread::Unreadable) => {
                gathered.missed(SearchArea::Material, &id, said_title(reading, &file));
            }
            Err(Unread::Absent) => {}
        }
    }
}

/// Whether the file is more than the app takes anywhere.
fn too_big(reading: &Reading<'_>, file: &Path) -> bool {
    fs::symlink_metadata(reading.work.path().join(file)).is_ok_and(|held| held.len() > MAX_FILE)
}

fn parsed(reading: &Reading<'_>, id: &str, file: &Path) -> Result<Parsed, Unread> {
    if too_big(reading, file) {
        return Err(Unread::Unreadable);
    }
    reading
        .memory
        .parsed(&reading.work, file, |source| Some(thing(id, source)))
}

/// The name of a file that gives nothing: the one it says, when it can be read, else its own.
fn said_title(reading: &Reading<'_>, file: &Path) -> String {
    if too_big(reading, file) {
        let stem = file.file_stem().unwrap_or_default();
        return stem.to_string_lossy().into_owned();
    }
    super::said_name(&reading.work, file)
}

fn thing(id: &str, source: &str) -> Parsed {
    let facts = id.starts_with("material/").then(|| material::facts(source));
    let canon = facts
        .as_ref()
        .map_or_else(|| parse_canon(source), |_| material::parse(source));
    let title = if canon.title.is_empty() {
        id.to_owned()
    } else {
        canon.title.clone()
    };
    let mut passages = Vec::new();
    if !canon.title.is_empty() {
        passages.push(Passage::head(SearchSpot::Title, canon.title.clone()));
    }
    passages.extend(said(
        "description",
        yaml_text(split(source).front, "description"),
    ));
    passages.extend(lines(&canon, facts.as_ref()));
    for note in canon_notes(source) {
        passages.extend(said("note", Some(markdown_prose(&note))));
    }
    let place = SearchPlace::Material {
        document_id: id.to_owned(),
        title,
        thing: facts.map(|facts| facts.kind.key().to_owned()),
    };
    Parsed::of(Some(place), passages)
}

/// What the file says apart from its lines, as a field with no name of its own.
fn said(key: &str, text: Option<String>) -> Option<Passage> {
    let text = text?.trim().replace('\n', " ");
    let spot = SearchSpot::Field {
        key: key.to_owned(),
        label: None,
    };
    (!text.is_empty()).then(|| Passage::new(spot, text))
}

/// The page a heading of a PDF opens, «Página 3».
fn page_of(title: &str) -> Option<u32> {
    title
        .trim_start_matches(|c: char| !c.is_ascii_digit())
        .parse()
        .ok()
}

/// The headings and the lines of a thing, in order.
struct Walk<'a> {
    canon: &'a Canon,
    /// Whether its headings are the pages of a PDF, which the app wrote and are not words to find.
    paged: bool,
    headed: usize,
    passages: Vec<Passage>,
}

impl Walk<'_> {
    /// The headings up to the one at `last`, each opening at the first line under it.
    fn headings(&mut self, last: usize) {
        while self.headed <= last {
            let Some(scene) = self.canon.scenes.get(self.headed) else {
                return;
            };
            if !self.paged {
                let under = self
                    .canon
                    .lines
                    .iter()
                    .find(|line| line.scene.is_some_and(|at| at >= self.headed));
                let spot = SearchSpot::Line {
                    line_id: under.map(|line| line.id.clone()),
                    speaker: None,
                    time: None,
                    page: None,
                };
                self.passages.push(Passage::new(spot, scene.title.clone()));
            }
            self.headed += 1;
        }
    }

    fn line(&mut self, line: &CanonLine) {
        if let Some(scene) = line.scene {
            self.headings(scene);
        }
        let page = line
            .scene
            .filter(|_| self.paged)
            .and_then(|at| page_of(&self.canon.scenes.get(at)?.title));
        let spot = SearchSpot::Line {
            line_id: Some(line.id.clone()),
            speaker: line.speaker.clone(),
            time: line.time.clone(),
            page,
        };
        self.passages.push(Passage::new(spot, line.text.clone()));
    }
}

fn lines(canon: &Canon, facts: Option<&Facts>) -> Vec<Passage> {
    let mut walk = Walk {
        canon,
        paged: facts.is_some_and(|facts| facts.pages.is_some()),
        headed: 0,
        passages: Vec::new(),
    };
    for line in &canon.lines {
        walk.line(line);
    }
    walk.headings(canon.scenes.len());
    walk.passages
}
