use vivarium_core::RootHeader;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::kit;
use crate::kit::templates::root_types_of;
use crate::roots;
use crate::story::index::{MapView, Timeline, read_map, read_timeline};
use crate::story::maps::arranged_order;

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
            let state = self.state();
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
            &root_types_of(&work),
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
            let state = self.state();
            (state.root()?.to_owned(), state.work(work_id)?)
        };
        let watching = lock(&self.mention_work).clone();
        if let Some(watching) = watching.filter(|watching| watching.directory.path() == work) {
            watching.watch_map();
        }
        read_timeline(&space, &work, &self.work_kit(&work), group, current)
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
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let config = kit::story(self.kit_for(work.path()))
            .ok_or_else(|| EngineError::Invalid("this kit has no story time".to_owned()))?;
        let mut root = roots::OpenRoot::read(work.path(), event_id)?;
        root.change_front(
            &mut state.store,
            &root_types_of(work.path()),
            base,
            |front| RootHeader::read(front)?.with_integer(&config.arranged, order),
        )?;
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
        self.work_timeline(work_id, None, None)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::{fs, sync::mpsc};

    use super::*;
    use crate::story::index::{Placement, ThreadState};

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
    fn maps_2_a_chapter_says_who_tells_it_or_who_tells_most_of_its_parts()
    -> Result<(), Box<dyn std::error::Error>> {
        const CHAPTER: &str = "branches/ep1-start/ch-02/branch.md";
        let (space, engine) = open_novel()?;
        let write = |path: &str, header: &str| {
            let source = format!("---\n{header}\n---\n\nNora vuelve.\n");
            fs::write(space.path().join("novel").join(path), source)
        };
        let told_by = |level: &str, root: &str| {
            format!(
                "type: Branch\nx-vivarium-level: {level}\nx-vivarium-point-of-view: \"/roots/characters/{root}.md\""
            )
        };
        let narrator = |group| {
            engine
                .work_map("novel", group, None)
                .map(|map| map.narrator)
        };
        write("roots/characters/iris.md", "type: Character\ntitle: Iris")?;
        assert_eq!(narrator(Some(CHAPTER))?, None);
        // One part of two is not most of them.
        for (part, teller) in [
            ("part-2", None),
            ("part-3", Some("roots/characters/nora.md")),
        ] {
            let file = format!("branches/ep1-start/ch-02/{part}.md");
            write(&file, &told_by("part", "nora"))?;
            assert_eq!(narrator(Some(CHAPTER))?.as_deref(), teller, "{part}");
        }
        write(CHAPTER, &told_by("chapter", "iris"))?;
        assert_eq!(
            narrator(Some(CHAPTER))?.as_deref(),
            Some("roots/characters/iris.md")
        );
        assert_eq!(narrator(None)?, None, "the whole work is told by nobody");
        Ok(())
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
        engine.serve_work("novel");
        let server = lock(&engine.server).vivarium.clone();
        let server = server.ok_or("nobody serves the work")?;
        let said = crate::team::api::tests::tool_server::text(
            &server.try_tool("read_story_state", Default::default()),
        );
        let said: serde_json::Value = serde_json::from_str(&said)?;
        let open = &said["threads"]["open"];
        assert_eq!(open["openTotal"], 1, "{open}");
        assert_eq!(open["open"][0]["name"], "El mapa");
        assert_eq!(open["open"][0]["plantedIn"], "Capítulo 1 (I)");
        assert_eq!(open["open"][0]["expectedClose"], serde_json::Value::Null);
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
