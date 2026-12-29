use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use vivarium_core::{RootHeader, order_between};

use crate::{
    EngineError,
    index::{MapView, Placement, ThreadState, Timeline, TimelineThread, read_map, read_timeline},
    roots,
    store::{self, Directory, review::MENTION_DISMISSALS},
};

use super::{
    Engine, lock,
    mentions::{FileStamp, file_stamp},
};

impl Engine {
    /// Reads the indexed relationships and appearances for the work or one grouping branch.
    ///
    /// # Errors
    /// If the work or the requested scope cannot be read.
    pub fn work_map(
        &self,
        work_id: &str,
        group: Option<&str>,
        current: Option<&str>,
    ) -> Result<MapView, EngineError> {
        let (space, work) = {
            let state = lock(&self.state);
            (state.root()?.to_owned(), state.work(work_id)?)
        };
        let watching = lock(&self.mention_work).clone();
        if let Some(watching) = watching.filter(|watching| watching.directory.path() == work) {
            watching.watch_map();
        }
        read_map(
            &space,
            &work,
            &self.work_kit(&work),
            &self.root_types_for(&work),
            group,
            current,
        )
    }
}

impl Engine {
    /// The story's events in story order, the parts in the order they are told and the threads the
    /// story opens, for the whole work or one grouping branch of it.
    ///
    /// # Errors
    /// If the work or the requested scope cannot be read.
    pub fn work_timeline(
        &self,
        work_id: &str,
        group: Option<&str>,
        current: Option<&str>,
    ) -> Result<Timeline, EngineError> {
        let (space, work) = {
            let state = lock(&self.state);
            (state.root()?.to_owned(), state.work(work_id)?)
        };
        let watching = lock(&self.mention_work).clone();
        if let Some(watching) = watching.filter(|watching| watching.directory.path() == work) {
            watching.watch_map();
        }
        read_timeline(&space, &work, &self.work_kit(&work), group, current)
    }

    /// The threads the story has opened and not closed or given up, planted-first, with where each was
    /// planted and what it should close on, for an assistant that must not forget them.
    ///
    /// # Errors
    /// If the work cannot be read.
    pub fn open_threads(&self, work_id: &str) -> Result<Vec<TimelineThread>, EngineError> {
        let timeline = self.work_timeline(work_id, None, None)?;
        Ok(timeline
            .threads
            .into_iter()
            .filter(|thread| thread.state == ThreadState::Open)
            .collect())
    }

    /// Puts an event whose words do not place it before another event, or last, by writing the
    /// order in its own header through the store. An event the words place cannot be arranged.
    ///
    /// # Errors
    /// If the event changed since the author saw it, its words place it already, or its header cannot
    /// be edited safely.
    pub fn arrange_event(
        &self,
        work_id: &str,
        event_id: &str,
        base: &str,
        before: Option<&str>,
    ) -> Result<Timeline, EngineError> {
        let timeline = self.work_timeline(work_id, None, None)?;
        let order = arranged_order(&timeline, event_id, before)?;
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let config = crate::kit::story(self.kit_for(&work))
            .ok_or_else(|| EngineError::Invalid("this kit has no story time".to_owned()))?;
        let _files = store::review::lock(&work)?;
        let mut root = roots::OpenRoot::read(&work, event_id)?;
        root.change_front(
            &mut state.store,
            &self.root_types_for(&work),
            base,
            |front| RootHeader::read(front)?.with_integer(&config.arranged, order),
        )?;
        if state
            .open_root
            .as_ref()
            .is_some_and(|open| open.matches(&work, event_id))
        {
            state.open_root = Some(root);
        }
        drop(_files);
        drop(state);
        self.refresh_mentions(&work, work_id);
        self.work_timeline(work_id, None, None)
    }
}

/// The order that puts the event before `before`, or after every placed event when there is none.
fn arranged_order(
    timeline: &Timeline,
    event_id: &str,
    before: Option<&str>,
) -> Result<i64, EngineError> {
    let event = timeline
        .events
        .iter()
        .find(|event| event.root.id == event_id)
        .ok_or_else(|| EngineError::NotFound(event_id.to_owned()))?;
    if event.placement == Placement::Words {
        return Err(EngineError::Invalid(
            "the words of this event already place it".to_owned(),
        ));
    }
    let others: Vec<_> = timeline
        .events
        .iter()
        .filter(|other| other.root.id != event_id)
        .collect();
    let at = match before {
        Some(id) => others
            .iter()
            .position(|other| other.root.id == id)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))?,
        None => others.len(),
    };
    let after = others.get(at).and_then(|other| other.order);
    let previous = others[..at].iter().rev().find_map(|other| other.order);
    Ok(order_between(previous, after))
}

#[derive(PartialEq, Eq)]
pub(super) struct MapSources(BTreeMap<PathBuf, FileStamp>);

impl MapSources {
    pub(super) fn read(work: &Directory) -> Self {
        let mut sources = Self(BTreeMap::new());
        sources.scan(work, Path::new("roots"));
        sources.scan(work, Path::new("branches"));
        sources.record(work, PathBuf::from("index.md"));
        sources.record(work, Path::new(".vivarium").join(MENTION_DISMISSALS));
        sources
    }

    fn scan(&mut self, work: &Directory, folder: &Path) {
        for (name, directory) in work.entries(folder).unwrap_or_default() {
            if name.to_str().is_none_or(|name| name.starts_with('.')) {
                continue;
            }
            let path = folder.join(name);
            if directory {
                self.scan(work, &path);
            } else if path.extension().is_some_and(|ext| ext == "md") {
                self.record(work, path);
            }
        }
    }

    fn record(&mut self, work: &Directory, path: PathBuf) {
        // Asked several times a second: the state of the file is enough, without opening it.
        if let Ok(metadata) = std::fs::symlink_metadata(work.path().join(&path))
            && metadata.is_file()
        {
            self.0.insert(path, file_stamp(&metadata));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, sync::mpsc};

    use super::*;
    use crate::index::{Placement, ThreadState};

    const GROUP: &str = "branches/setup/branch.md";

    #[test]
    fn maps_2_counts_prose_in_the_levels_declared_by_another_work()
    -> Result<(), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        fs::write(space.path().join("vivarium.yml"), "")?;
        write_manual(&space.path().join("manual"))?;
        let (events, _inbox) = mpsc::channel();
        let engine = Engine::start(events, String::new)?;
        engine.open_space(space.path());
        engine.open_work("manual")?;

        let map = engine.work_map("manual", Some(GROUP), None)?;
        assert_eq!(map.groups[0].label, "Setup");
        assert_eq!(map.nodes.len(), 1);
        assert_eq!(map.nodes[0].root.name, "Fuse");
        assert_eq!(map.nodes[0].mentions, 1);
        // The card says where the root is named as its own page does, so the node carries the parts that name it.
        assert_eq!(map.nodes[0].branches, vec!["branches/setup/safety.md"]);
        Ok(())
    }

    #[test]
    fn a_text_outside_every_work_is_spelt_with_the_space_words_and_no_root_names()
    -> Result<(), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        fs::write(space.path().join("vivarium.yml"), "")?;
        write_manual(&space.path().join("manual"))?;
        let (events, _inbox) = mpsc::channel();
        let engine = Engine::start(events, String::new)?;
        engine.open_space(space.path());
        let outside = engine.spelling_context(None)?;
        assert!(outside.enabled());
        let inside = engine.spelling_context(Some("manual"))?;
        // The work's roots («Fuse», «Relay») are accepted words in it and not outside it.
        assert_ne!(
            outside.checked(Vec::new()).context,
            inside.checked(Vec::new()).context
        );
        Ok(())
    }

    fn write_novel(work: &Path) -> std::io::Result<()> {
        let episode = "branches/ep1-start";
        fs::create_dir_all(work.join("roots/events"))?;
        fs::create_dir_all(work.join("roots/threads"))?;
        fs::create_dir_all(work.join("roots/characters"))?;
        for chapter in ["ch-01", "ch-02"] {
            fs::create_dir_all(work.join(episode).join(chapter))?;
        }
        let root = |kind: &str, title: &str, extra: &str| {
            format!("---\ntype: {kind}\ntitle: {title}\n{extra}---\n")
        };
        let branch = |level: &str, order: u32, status: &str, body: &str| {
            format!(
                "---\ntype: Branch\nx-vivarium-level: {level}\nx-vivarium-order: {order}\n{status}---\n\n{body}\n"
            )
        };
        let files = [
            ("index.md", "---\nokf_version: \"0.3\"\ntitle: Novela\nx-vivarium-kit: long-form-narrative\n---\n".to_owned()),
            ("roots/characters/nora.md", root("Character", "Nora", "")),
            ("roots/events/storm.md", root("Event", "La tormenta", "x-vivarium-when: día 3 · noche\n")),
            ("roots/events/wedding.md", root("Event", "La boda", "x-vivarium-when: otoño del año 2\n")),
            ("roots/events/pact.md", root("Event", "El pacto", "x-vivarium-when: hace mucho\n")),
            ("roots/events/flood.md", root("Event", "La riada", "")),
            ("roots/threads/map.md", root("Thread", "El mapa", "x-vivarium-state: abierto\n")),
            ("roots/threads/debt.md", root("Thread", "La deuda", "x-vivarium-state: cerrado\n")),
            (&format!("{episode}/branch.md"), branch("episode", 1, "", "Empieza.")),
            (&format!("{episode}/ch-01/branch.md"), branch("chapter", 1, "", "")),
            (&format!("{episode}/ch-01/part-1.md"), branch("part", 1, "status: stable\n", "Nora recordó La boda. Entonces vio El mapa y La deuda.")),
            (&format!("{episode}/ch-02/branch.md"), branch("chapter", 2, "", "")),
            (&format!("{episode}/ch-02/part-1.md"), branch("part", 1, "status: draft\n", "Antes de La boda hubo La tormenta, y Nora pagó La deuda. Luego El pacto.")),
        ];
        for (path, source) in files {
            fs::write(work.join(path), source)?;
        }
        Ok(())
    }

    fn open_novel() -> Result<(tempfile::TempDir, Engine), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        fs::write(space.path().join("vivarium.yml"), "")?;
        fs::create_dir_all(space.path().join("novel"))?;
        write_novel(&space.path().join("novel"))?;
        let (events, _inbox) = mpsc::channel();
        let engine = Engine::start(events, String::new)?;
        engine.open_space(space.path());
        engine.open_work("novel")?;
        Ok((space, engine))
    }

    #[test]
    fn timeline_1_events_come_in_story_order_and_parts_say_if_they_are_drafts()
    -> Result<(), Box<dyn std::error::Error>> {
        let (_space, engine) = open_novel()?;
        let timeline = engine.work_timeline("novel", None, None)?;
        let events: Vec<_> = timeline
            .events
            .iter()
            .map(|event| (event.root.name.as_str(), event.placement))
            .collect();
        assert_eq!(
            events,
            [
                ("La tormenta", Placement::Words),
                ("La boda", Placement::Words),
                ("El pacto", Placement::Unplaced),
                ("La riada", Placement::Unplaced),
            ]
        );
        let drafts: Vec<_> = timeline.parts.iter().map(|part| part.draft).collect();
        assert_eq!(drafts, [false, true]);
        let told: Vec<_> = timeline
            .events
            .iter()
            .map(|event| event.told_in.clone())
            .collect();
        assert_eq!(told, [vec![1], vec![0, 1], vec![1], vec![]]);
        Ok(())
    }

    #[test]
    fn threads_3_a_thread_spans_from_where_it_is_planted_to_where_it_closes()
    -> Result<(), Box<dyn std::error::Error>> {
        let (_space, engine) = open_novel()?;
        let timeline = engine.work_timeline("novel", None, None)?;
        let threads: Vec<_> = timeline
            .threads
            .iter()
            .map(|thread| {
                let name = thread.root.name.as_str();
                (name, thread.state, thread.start, thread.end, thread.waiting)
            })
            .collect();
        assert_eq!(
            threads,
            [
                ("El mapa", ThreadState::Open, Some(0), None, true),
                ("La deuda", ThreadState::Closed, Some(0), Some(1), false),
            ]
        );
        Ok(())
    }

    #[test]
    fn threads_2_only_the_open_threads_are_offered_to_the_assistant()
    -> Result<(), Box<dyn std::error::Error>> {
        let (_space, engine) = open_novel()?;
        let open = engine.open_threads("novel")?;
        assert_eq!(open.len(), 1);
        assert_eq!(open[0].root.name, "El mapa");
        assert_eq!(open[0].planted_in.as_deref(), Some("Parte (I)"));
        assert!(open[0].open_ended);
        Ok(())
    }

    #[test]
    fn threads_4_a_thread_is_also_told_in_the_parts_its_own_text_links()
    -> Result<(), Box<dyn std::error::Error>> {
        let (space, engine) = open_novel()?;
        let link = |chapter: &str, file: &str| {
            format!("[{chapter}](../../branches/ep1-start/{chapter}/{file}.md)")
        };
        let write = |name: &str, title: &str, body: String| {
            let source = format!("---\ntype: Thread\ntitle: {title}\n---\n\n{body}\n");
            fs::write(
                space.path().join(format!("novel/roots/threads/{name}.md")),
                source,
            )
        };
        // No part says this name, and the parts named in one chapter only come back in another.
        write(
            "oath",
            "Nora contra la marea",
            format!("Se planta en {}.", link("ch-01", "part-1")),
        )?;
        write(
            "map",
            "El mapa",
            format!("Vuelve en {}.", link("ch-02", "part-1")),
        )?;
        // A chapter is not a part: linking it tells nothing.
        write("tide", "La bajamar", link("ch-01", "branch"))?;
        engine.open_work("novel")?;
        let timeline = engine.work_timeline("novel", None, None)?;
        assert_eq!(timeline.parts.len(), 2);
        let found = |name: &str| {
            timeline
                .threads
                .iter()
                .find(|thread| thread.root.name == name)
                .map(|thread| (thread.start, thread.waiting, thread.away))
        };
        assert_eq!(
            found("Nora contra la marea"),
            Some((Some(0), true, Some(1)))
        );
        assert_eq!(found("El mapa"), Some((Some(0), false, None)));
        assert_eq!(found("La bajamar"), Some((None, false, None)));
        Ok(())
    }

    #[test]
    fn timeline_4_arranging_an_event_writes_its_order_through_the_store_and_only_when_its_words_do_not_place_it()
    -> Result<(), Box<dyn std::error::Error>> {
        let (space, engine) = open_novel()?;
        let before = engine.work_timeline("novel", None, None)?;
        let pact = before
            .events
            .iter()
            .find(|event| event.root.name == "El pacto");
        let storm = before
            .events
            .iter()
            .find(|event| event.root.name == "La tormenta");
        let (Some(pact), Some(storm)) = (pact, storm) else {
            return Err("the events are missing".into());
        };
        let moved = engine.arrange_event(
            "novel",
            &pact.root.id,
            &pact.root.revision,
            Some(&storm.root.id),
        )?;
        let names: Vec<_> = moved
            .events
            .iter()
            .map(|event| event.root.name.as_str())
            .collect();
        assert_eq!(names, ["El pacto", "La tormenta", "La boda", "La riada"]);
        assert_eq!(moved.events[0].placement, Placement::Arranged);
        let file = fs::read_to_string(space.path().join("novel").join(&pact.root.id))?;
        assert!(file.contains("x-vivarium-story-order: "), "{file}");
        assert!(file.contains("x-vivarium-when: hace mucho"), "{file}");
        let refused = engine.arrange_event("novel", &storm.root.id, &storm.root.revision, None);
        assert!(matches!(refused, Err(EngineError::Invalid(_))));
        Ok(())
    }

    #[test]
    fn timeline_5_a_chapter_shows_only_what_is_told_in_it() -> Result<(), Box<dyn std::error::Error>>
    {
        let (_space, engine) = open_novel()?;
        let whole = engine.work_timeline("novel", None, None)?;
        let chapter = whole
            .groups
            .iter()
            .find(|group| group.label == "Capítulo 1")
            .map(|group| group.id.clone());
        let Some(chapter) = chapter else {
            return Err("chapter 1 is missing".into());
        };
        let one = engine.work_timeline("novel", Some(&chapter), None)?;
        let names: Vec<_> = one
            .events
            .iter()
            .map(|event| event.root.name.as_str())
            .collect();
        assert_eq!(names, ["La boda"]);
        assert_eq!(one.parts.len(), 1);
        Ok(())
    }

    fn write_manual(work: &Path) -> std::io::Result<()> {
        fs::create_dir_all(work.join("roots/glossary"))?;
        fs::create_dir_all(work.join("branches/setup"))?;
        for (path, source) in [
            (
                "index.md",
                "---\nokf_version: \"0.3\"\ntitle: Guide\nx-vivarium-kit: workshop-manual\n---\n",
            ),
            (
                "roots/glossary/fuse.md",
                "---\ntype: Term\ntitle: Fuse\n---\n",
            ),
            (
                "roots/glossary/relay.md",
                "---\ntype: Term\ntitle: Relay\n---\n",
            ),
            (
                GROUP,
                "---\ntype: Branch\nx-vivarium-level: chapter\ntitle: Setup\n---\n",
            ),
            (
                "branches/setup/safety.md",
                "---\ntype: Branch\nx-vivarium-level: section\nstatus: stable\n---\n\nCheck the fuse.\n",
            ),
        ] {
            fs::write(work.join(path), source)?;
        }
        Ok(())
    }
}
