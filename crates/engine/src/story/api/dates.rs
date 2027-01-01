//! E162 · what Vivarium understands of a date, said before it is saved.

use vivarium_core::{Dating, Grain, StoryClock, When, properties_of, read_date, read_front, split};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit::{self, StoryConfig};
use crate::roots::{self, property_views};
use crate::story::payload::{DatePart, MomentRoot, RootMoments, Understanding};

impl Engine {
    /// What the words `text` say, for the property `key` of a root of the work `work_id`, when that
    /// property holds a moment of the story; nothing otherwise.
    ///
    /// # Errors
    /// [`EngineError`] when the work cannot be read.
    pub fn understand_date(
        &self,
        work_id: &str,
        key: &str,
        text: &str,
    ) -> Result<Option<Understanding>, EngineError> {
        let work = self.state().work(work_id)?;
        let kit = self.work_kit(&work);
        let Some(config) = kit::story(&kit) else {
            return Ok(None);
        };
        if config.when != key || text.trim().is_empty() {
            return Ok(None);
        }
        Ok(Some(said(&config, &kit.bring_in.retired.months, text)))
    }

    /// What `text` says as a moment of any work, for a property that holds one: read with the
    /// work's own calendar, or with the default kit's when it has none (E162).
    ///
    /// # Errors
    /// [`EngineError`] when the work cannot be read.
    pub fn understand_moment(
        &self,
        work_id: &str,
        text: &str,
    ) -> Result<Option<Understanding>, EngineError> {
        let work = self.state().work(work_id)?;
        if text.trim().is_empty() {
            return Ok(None);
        }
        Ok(kit::calendar(&self.work_kit(&work))
            .map(|(config, months)| said(&config, &months, text)))
    }

    /// What the roots of a work say of the months, all of them at once, with what each moment is
    /// understood to say (E162). Each root is read once; nothing is written.
    ///
    /// # Errors
    /// [`EngineError`] when the work or its roots cannot be read.
    pub fn root_moments(&self, work_id: &str) -> Result<RootMoments, EngineError> {
        let work = self.state().work(work_id)?;
        let calendar = kit::calendar(&self.work_kit(&work));
        let mut read = RootMoments::default();
        for (id, source) in roots::root_texts(&work)? {
            let properties = moments_of(&source);
            let written = properties.iter().filter_map(written_moment);
            for (config, months, words) in written.filter_map(|words| {
                let (config, months) = calendar.as_ref()?;
                Some((config, months, words))
            }) {
                read.understood
                    .entry(words.to_owned())
                    .or_insert_with(|| said(config, months, words));
            }
            if !properties.is_empty() {
                read.roots.push(MomentRoot { id, properties });
            }
        }
        Ok(read)
    }
}

/// The properties of a root's file that hold a moment.
fn moments_of(source: &str) -> Vec<property_views::PropertyView> {
    let turned = roots::turned(source);
    let properties =
        read_front(split(&turned).front).map_or_else(Vec::new, |data| properties_of(&data));
    properties
        .iter()
        .map(property_views::property)
        .filter(|property| property.holds == "moment")
        .collect()
}

/// The words of the moment a property holds now.
fn written_moment(property: &property_views::PropertyView) -> Option<&str> {
    let words = property.values.last()?.words.first()?.trim();
    (!words.is_empty()).then_some(words)
}

fn said(config: &StoryConfig, months: &[String], text: &str) -> Understanding {
    if StoryClock::new(&config.vocabulary()).parse(text).is_some() {
        return Understanding::Story;
    }
    read_date(text, &config.date_words(months)).map_or(Understanding::Text, |dating| {
        understood(&dating, config.era_label())
    })
}

fn understood(dating: &Dating, era: &str) -> Understanding {
    let part = |when: When| DatePart {
        year: when.year.map(i32::unsigned_abs),
        before_era: when.year.is_some_and(i32::is_negative),
        month: when.month,
        day: when.day,
    };
    Understanding::Date {
        from: part(dating.from),
        to: part(dating.to),
        approximate: dating.approximate,
        era: era.to_owned(),
        epoch: dating.grain == Grain::Century,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::roots::property_views::PropertyChange;
    use crate::story::index::Placement;

    type Test = Result<(), Box<dyn std::error::Error>>;

    fn novel() -> Result<(tempfile::TempDir, Engine), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        fs::write(
            space.path().join("vivarium.yml"),
            "vivarium: 1\nkind: author-space\n",
        )?;
        let events = space.path().join("work/roots/events");
        fs::create_dir_all(&events)?;
        fs::write(
            space.path().join("work/index.md"),
            "---\nokf_version: \"0.3\"\ntitle: Mareas\nx-vivarium-kit: long-form-narrative\n---\n",
        )?;
        for (file, title, when) in [
            ("flood", "La riada", "hacia 1920"),
            ("dock", "El muelle", "1789"),
            ("song", "La canción", "cuando llovía"),
        ] {
            fs::write(
                events.join(format!("{file}.md")),
                format!(
                    "---\ntype: Event\ntitle: {title}\nx-vivarium-when: {when}\n---\n\nUn hecho.\n"
                ),
            )?;
        }
        let (sender, receiver) = std::sync::mpsc::channel();
        std::mem::forget(receiver);
        let engine = Engine::start(sender, || "2026-12-12T12:00:00Z".to_owned())?;
        engine.open_space(space.path());
        engine.open_work("work")?;
        Ok((space, engine))
    }

    #[test]
    fn e162_dates_place_their_events_in_years_with_the_rough_one_soft() -> Test {
        let (_space, engine) = novel()?;
        let timeline = engine.work_timeline("work", None, None)?;
        let events: Vec<_> = timeline
            .events
            .iter()
            .map(|event| {
                let mark = event
                    .marks
                    .as_ref()
                    .and_then(|marks| marks.years.as_deref());
                (event.root.name.as_str(), event.placement, event.soft, mark)
            })
            .collect();
        assert_eq!(
            events,
            [
                ("El muelle", Placement::Words, false, Some("1789")),
                ("La riada", Placement::Words, true, Some("1920")),
                ("La canción", Placement::Unplaced, false, None),
            ]
        );
        Ok(())
    }

    #[test]
    fn e162_what_is_understood_is_said_before_saving() -> Test {
        let (_space, engine) = novel()?;
        let said = |text| engine.understand_date("work", "x-vivarium-when", text);
        assert!(matches!(
            said("hacia 1920")?,
            Some(Understanding::Date {
                approximate: true,
                ..
            })
        ));
        assert_eq!(said("día 3 · noche")?, Some(Understanding::Story));
        assert_eq!(said("cuando llovía")?, Some(Understanding::Text));
        assert_eq!(
            engine.understand_date("work", "x-vivarium-where", "1920")?,
            None
        );
        Ok(())
    }

    #[test]
    fn e162_a_work_with_no_calendar_of_its_own_says_what_it_understands() -> Test {
        let space = tempfile::tempdir()?;
        fs::write(
            space.path().join("vivarium.yml"),
            "vivarium: 1\nkind: author-space\n",
        )?;
        fs::create_dir_all(space.path().join("work"))?;
        fs::write(
            space.path().join("work/index.md"),
            "---\nokf_version: \"0.3\"\ntitle: Pan\nx-vivarium-kit: free\n---\n",
        )?;
        let (sender, receiver) = std::sync::mpsc::channel();
        std::mem::forget(receiver);
        let engine = Engine::start(sender, || "2026-12-12T12:00:00Z".to_owned())?;
        engine.open_space(space.path());
        assert!(matches!(
            engine.understand_moment("work", "de febrero a abril")?,
            Some(Understanding::Date { from, to, .. }) if from.month == Some(2) && to.month == Some(4)
        ));
        assert_eq!(engine.understand_moment("work", " ")?, None);
        Ok(())
    }

    #[test]
    fn e161_an_event_converted_with_words_nobody_reads_stays_on_the_timeline() -> Test {
        let (space, engine) = novel()?;
        let id = "roots/events/song.md";
        let name = "Vivarium trial".to_owned();
        let add = PropertyChange::Add {
            name: name.clone(),
            holds: "text".to_owned(),
        };
        for change in [add, PropertyChange::Remove { name }] {
            let base = engine.root_properties("work", id)?.revision;
            engine.change_root_property("work", id, &base, &change)?;
        }
        let file = fs::read_to_string(space.path().join("work").join(id))?;
        assert!(file.contains("x-vivarium-properties"), "{file}");
        assert!(!file.contains("x-vivarium-when"), "{file}");
        let timeline = engine.work_timeline("work", None, None)?;
        let song = timeline
            .events
            .iter()
            .find(|event| event.root.name == "La canción")
            .ok_or("the event is gone")?;
        assert_eq!(song.placement, Placement::Unplaced);
        assert_eq!(song.when.as_deref(), Some("cuando llovía"));
        Ok(())
    }

    #[test]
    fn e161_a_root_that_is_no_event_needs_a_moment_understood_or_arranged() -> Test {
        let (space, engine) = novel()?;
        for (title, when, order) in [
            ("Glicinia", "cuando florezca", ""),
            ("Higuera", "hacia 1930", ""),
            ("Parra", "cuando madure", "x-vivarium-story-order: 7\n"),
        ] {
            fs::write(
                space.path().join(format!("work/roots/events/{title}.md")),
                format!(
                    "---\ntype: Character\ntitle: {title}\n{order}x-vivarium-properties:\n  - name: Poda\n    holds: moment\n    values:\n      - value: {when}\n---\n"
                ),
            )?;
        }
        let timeline = engine.work_timeline("work", None, None)?;
        let names: Vec<_> = timeline
            .events
            .iter()
            .map(|e| e.root.name.as_str())
            .collect();
        assert!(
            names.contains(&"Higuera") && names.contains(&"Parra"),
            "{names:?}"
        );
        assert!(!names.contains(&"Glicinia"), "{names:?}");
        Ok(())
    }
}
