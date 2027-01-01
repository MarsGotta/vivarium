//! What says how the author writes: the tone and the skills of the work, and the voice, the practice and
//! what she learned, which become documents of the space.

use vivarium_core::{
    adopt_front, after_heading, extra_front, new_file, new_index, new_log, numbered, section_named,
    split,
};

use super::Planner;
use crate::bring_in::migration::plan::{self, accepted};
use crate::bring_in::migration::scan::{ExtraKind, Role};
use crate::bring_in::migration::units::{Make, Unit, Write};
use crate::bring_in::migration::view::GroupKind;

/// The text of the voice without its «Registro» section, and what that section says.
fn apart_register(body: &str) -> (String, Option<String>) {
    let register = vivarium_core::section_named(body, &["Registro".to_owned()]);
    let Some(section) = register else {
        return (body.to_owned(), None);
    };
    let mut voice = body[..section.heading.0].to_owned();
    voice.push_str(body[section.body.1..].trim_start_matches('\n'));
    (
        voice.trim_end().to_owned(),
        Some(body[section.body.0..section.body.1].trim().to_owned()),
    )
}

/// The log of the voice: new, or holding what the voice's own register said.
fn log_with(register: Option<String>) -> String {
    match register {
        Some(text) if !text.is_empty() => format!("{}\n{text}\n", new_log().trim_end()),
        _ => new_log(),
    }
}

/// The id of the document an extra source makes in the proposal, and the label of its step.
fn extra_words(kind: ExtraKind) -> (&'static str, &'static str) {
    match kind {
        ExtraKind::Voice => ("documents:voice", "Voz"),
        ExtraKind::Practice => ("documents:practice", "Guía de práctica"),
        ExtraKind::Learnings => ("documents:learnings", "Preferencias"),
        ExtraKind::Retired => ("documents:decisions", "Decisiones de la trama"),
    }
}

impl Planner<'_> {
    pub(super) fn tone(&mut self) {
        for found in self.scan.of(Role::Tone) {
            let target = self.taken.unique("tone.md".to_owned());
            self.units.push(Unit {
                to: Vec::new(),
                label: "Tono".to_owned(),
                moves: vec![self.sp(&found.rel)],
                writes: vec![Write {
                    target: self.sp(&target),
                    make: Make::Document {
                        kind: "Tone".to_owned(),
                        source: self.sp(&found.rel),
                    },
                }],
            });
        }
    }

    pub(super) fn skills(&mut self) {
        let mut skills: Vec<(String, Vec<&str>)> = Vec::new();
        for found in self.scan.of(Role::Skill) {
            let name = found.rel.split('/').nth(1).unwrap_or_default().to_owned();
            match skills.iter_mut().find(|(known, _)| *known == name) {
                Some((_, files)) => files.push(&found.rel),
                None => skills.push((name, vec![&found.rel])),
            }
        }
        for (name, files) in skills {
            let unit = Unit {
                to: Vec::new(),
                label: format!("Skills · {}", numbered(&name).1),
                moves: files.iter().map(|rel| self.sp(rel)).collect(),
                writes: files
                    .iter()
                    .map(|rel| Write {
                        target: (*rel).to_owned(),
                        make: Make::Raw {
                            source: self.sp(rel),
                        },
                    })
                    .collect(),
            };
            self.units.push(unit);
        }
    }

    /// What the author's skill for their voice, their guide of what to practise and their log of what
    /// they learned become in the space.
    pub(super) fn space_documents(&mut self) {
        if !accepted(self.record, GroupKind::Documents) {
            return;
        }
        let documents = plan::documents(self.scan, self.kit);
        for extra in &self.scan.extras {
            let (id, label) = extra_words(extra.kind);
            if !documents.iter().any(|document| document.id == id) {
                continue;
            }
            let writes = match extra.kind {
                ExtraKind::Voice => self.voice(&extra.rel, &extra.text),
                ExtraKind::Practice => self.practice(&extra.rel, &extra.text),
                ExtraKind::Learnings => self.learnings(&extra.rel, &extra.text),
                ExtraKind::Retired => self.decisions(&extra.rel, &extra.text),
            };
            if writes.is_empty() {
                continue;
            }
            // The voice and the practice guide have one source from now on: the original goes to the archive.
            let moves = match extra.kind {
                ExtraKind::Voice | ExtraKind::Practice
                    if !self
                        .units
                        .iter()
                        .any(|unit| unit.moves.contains(&extra.rel)) =>
                {
                    vec![extra.rel.clone()]
                }
                _ => Vec::new(),
            };
            let to = moves.iter().map(|rel| format!("archive/{rel}")).collect();
            self.units.push(Unit {
                to,
                label: label.to_owned(),
                moves,
                writes,
            });
        }
    }

    fn voice(&self, rel: &str, skill: &str) -> Vec<Write> {
        let words = &self.kit.bring_in;
        if self.space.join("voice").exists() || words.voice_kind.is_empty() {
            return Vec::new();
        }
        let body = split(skill).body.trim();
        let (source, body) = extra_front(body).unwrap_or(("", body));
        let (voice, log) = apart_register(body);
        let current = adopt_front(
            &format!(
                "{}\n{}\n",
                new_file("current", &words.voice_name),
                voice.trim()
            ),
            source,
        );
        [
            ("voice/index.md".to_owned(), new_index()),
            (format!("voice/current/{}.md", words.voice_kind), current),
            ("voice/log.md".to_owned(), log_with(log)),
        ]
        .into_iter()
        .map(|(target, text)| {
            let current = target.starts_with("voice/current/");
            let log = target == "voice/log.md";
            Write {
                make: Make::Moved {
                    text,
                    source: rel.to_owned(),
                    // The voice itself is the skill; its register is in the log, and a link to it goes there.
                    whole: current,
                    claims: if log {
                        vec!["registro".to_owned()]
                    } else {
                        Vec::new()
                    },
                },
                target,
            }
        })
        .collect()
    }

    /// The log of what the author learned becomes proposed rules, none of them accepted.
    fn learnings(&self, rel: &str, log: &str) -> Vec<Write> {
        let target = "voice/preferences.md";
        let found = vivarium_core::from_learnings(log, rel);
        if found.is_empty() || self.space.join(target).exists() {
            return Vec::new();
        }
        vec![Write {
            target: target.to_owned(),
            make: Make::Text {
                text: vivarium_core::proposals_file(&found),
            },
        }]
    }

    fn practice(&self, rel: &str, guide: &str) -> Vec<Write> {
        let words = &self.kit.bring_in;
        if words.practice_path.is_empty() || self.space.join(&words.practice_path).exists() {
            return Vec::new();
        }
        let body = split(guide).body;
        let now = practice_now_text(body, words);
        let title = words
            .practice_seed
            .lines()
            .next()
            .unwrap_or("# Guía de práctica");
        let head = match now {
            Some(now) => format!("{title}\n\n## {}\n\n{now}\n", words.practice_now),
            None => words.practice_seed.clone(),
        };
        let text = format!("{}\n{}", head.trim_end(), after_heading(body));
        let text = adopt_front(&text, extra_front(body).map_or("", |(source, _)| source));
        vec![Write {
            target: words.practice_path.clone(),
            make: Make::Moved {
                text,
                source: rel.to_owned(),
                whole: true,
                claims: Vec::new(),
            },
        }]
    }
}

/// What the author practises now, for the «now» section of the guide brought in: what the last row of
/// the guide's practice log says comes next, with the day it was noted, or else the first paragraph of
/// the section the kit names for it («Qué practicar», «Dónde estás»).
pub(in crate::bring_in::migration) fn practice_now_text(
    body: &str,
    words: &vivarium_core::BringIn,
) -> Option<String> {
    if let Some(next) = vivarium_core::practice_next(body, &words.practice_next_columns) {
        return Some(next.day.map_or_else(
            || next.text.clone(),
            |day| {
                format!(
                    "{}\n\n_{}_",
                    next.text,
                    words.practice_noted.replace("{date}", &day)
                )
            },
        ));
    }
    section_named(body, &words.practice_now_sections).and_then(|section| {
        body[section.body.0..section.body.1]
            .split("\n\n")
            .map(str::trim)
            .find(|paragraph| !paragraph.is_empty() && !paragraph.starts_with('#'))
            .map(|paragraph| {
                paragraph
                    .lines()
                    .map(str::trim)
                    .collect::<Vec<_>>()
                    .join(" ")
            })
    })
}
