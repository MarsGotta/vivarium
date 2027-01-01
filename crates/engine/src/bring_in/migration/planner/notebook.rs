//! What becomes an entry of the notebook: the retired phrases of the author's list and the rules a guide
//! says are decided.

use vivarium_core::{RootSpec, quote, root_file, section_named, slug};

use super::Planner;
use crate::bring_in::migration::plan::accepted;
use crate::bring_in::migration::scan::Role;
use crate::bring_in::migration::units::{Make, Unit, Write};
use crate::bring_in::migration::view::GroupKind;
use crate::kit::{self, DecisionsConfig};
use crate::notebook::{DECISION, KindDef};
use crate::store::layout::NOTEBOOK;

/// The front matter lines of a notebook entry made of retired phrases: the day when the list says it, what
/// holds now, the phrases and, for a decision, its state.
fn entry_lines(
    config: &DecisionsConfig,
    kind: &KindDef,
    since: &Option<String>,
    now: Option<&str>,
    members: &[vivarium_core::RetiredEntry],
    state: &str,
) -> Vec<String> {
    let decision = kind.id == DECISION;
    let mut lines = Vec::new();
    if let Some(day) = since {
        let key = if decision {
            &config.decided_on
        } else {
            &config.notebook.date
        };
        lines.push(format!("{key}: {}", quote(day)));
    }
    if let Some(now) = now {
        lines.push(format!("{}: {}", config.decision, quote(now)));
    }
    lines.push(format!("{}:", config.retired_phrases));
    lines.extend(
        members
            .iter()
            .map(|entry| format!("  - {}", quote(&entry.phrase))),
    );
    if decision {
        lines.push(format!("{}: {state}", config.state));
    }
    lines
}

impl Planner<'_> {
    /// The decisions of the log made of the author's list of retired phrases: the phrases that share why
    /// they were retired, or what holds now, are one decision; the rest are one decision of their own.
    /// The list itself stays where it is, and each decision says where it came from.
    pub(super) fn decisions(&mut self, from: &str, list: &str) -> Vec<Write> {
        let Some(config) = kit::decisions(self.kit) else {
            return Vec::new();
        };
        let entries = vivarium_core::read_retired_list(list, &self.kit.bring_in.retired);
        // The phrases that share why, who and until when they were retired are one entry.
        type Key = (Option<String>, Option<String>, Option<String>);
        let mut groups: Vec<(Key, Vec<vivarium_core::RetiredEntry>)> = Vec::new();
        for entry in entries {
            let key = (
                entry
                    .reason
                    .as_deref()
                    .or(entry.now.as_deref())
                    .map(vivarium_core::without_attribution),
                entry.who.clone(),
                entry.until.clone(),
            );
            match groups.iter_mut().find(|(known, _)| *known == key) {
                Some((_, members)) => members.push(entry),
                None => groups.push((key, vec![entry])),
            }
        }
        // Titles are short, so two entries can come out alike: the later one gets more of its reason.
        let mut titles: Vec<String> = Vec::new();
        let mut writes = Vec::new();
        for ((key, _, _), members) in groups {
            let now = members.iter().find_map(|entry| entry.now.as_deref());
            let title = now.or(key.as_deref()).map_or_else(
                || "Frases retiradas".to_owned(),
                |text| {
                    let bare = |title: &str| title.trim_end_matches('…').to_lowercase();
                    let mut chosen = vivarium_core::short_title(text);
                    for limit in [110, 200] {
                        if !titles.iter().any(|known| bare(known) == bare(&chosen)) {
                            break;
                        }
                        chosen = vivarium_core::short_title_within(text, limit);
                    }
                    chosen
                },
            );
            titles.push(title.clone());
            writes.push(self.decision_write(&config, from, &title, &members));
        }
        writes
    }

    /// The notebook entry of one group of phrases that share a reason. The kind comes from the label the
    /// list gave or, failing that, the words of the reason; the phrases stay with the entry whatever the
    /// kind, so Revisar goes on warning about them.
    fn decision_write(
        &mut self,
        config: &DecisionsConfig,
        from: &str,
        title: &str,
        members: &[vivarium_core::RetiredEntry],
    ) -> Write {
        let words = &self.kit.bring_in.retired;
        let kind = vivarium_core::classify_retired(members, words);
        let kind = config.kind(&kind).unwrap_or_else(|| config.decision_kind());
        let now = members.iter().find_map(|entry| entry.now.as_deref());
        let reason = members.iter().find_map(|entry| entry.reason.as_deref());
        let since = members
            .iter()
            .filter_map(|entry| entry.since.as_deref())
            .min()
            .map(str::to_owned)
            .or_else(|| reason.and_then(|why| vivarium_core::day_in(why, &words.months)));
        let state = self.state_of(&[title, now.unwrap_or_default(), reason.unwrap_or_default()]);
        let mut lines = entry_lines(config, &kind, &since, now, members, state);
        let who = members.iter().find_map(|entry| entry.who.as_deref());
        let until = members.iter().find_map(|entry| entry.until.as_deref());
        let said = match (who, until) {
            (Some(who), Some(until)) => Some(format!("**Quién.** {who}. **Hasta.** {until}.")),
            (Some(who), None) => Some(format!("**Quién.** {who}.")),
            (None, Some(until)) => Some(format!("**Hasta.** {until}.")),
            (None, None) => None,
        };
        // The reason is the body unless the title already says all of it.
        let reason = reason.filter(|why| vivarium_core::without_attribution(why) != title);
        lines.push(format!("{}: {}", config.notebook.origin, quote(from)));
        // Who and until when are fields too, so that Quién sabe qué can filter on them; the text keeps saying them.
        lines.extend(who.map(|who| format!("{}: {}", config.notebook.who, quote(who))));
        lines.extend(until.map(|until| format!("{}: {}", config.notebook.until, quote(until))));
        let body = [reason.map(str::to_owned), said]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("\n\n");
        let text = root_file(&RootSpec {
            kind: &kind.type_id,
            title,
            draft: false,
            lines,
            sources: Vec::new(),
            body: &body,
        });
        let target = self
            .taken
            .unique(format!("{}/{}/{}.md", NOTEBOOK, kind.folder, slug(title)));
        Write {
            target: self.sp(&target),
            make: Make::Text { text },
        }
    }

    /// The rules a guide says are already decided, one decision of the notebook for each row of its table.
    pub(super) fn decided_rules(&mut self) {
        if !accepted(self.record, GroupKind::Documents) {
            return;
        }
        let Some(config) = kit::decisions(self.kit) else {
            return;
        };
        let kind = config.decision_kind();
        let mut writes = Vec::new();
        for found in self.scan.of(Role::Guide) {
            let Some(text) = found.text.as_deref() else {
                continue;
            };
            let Some(section) = section_named(text, &self.kit.bring_in.decided_sections) else {
                continue;
            };
            for row in vivarium_core::rows_of(text, section.body.0, section.body.1) {
                let rule: Vec<&str> = row.fields.iter().map(|(_, value)| value.as_str()).collect();
                let rule = rule.join(" ");
                let mut lines = Vec::new();
                if let Some(day) = vivarium_core::day_in(&rule, &self.kit.bring_in.retired.months) {
                    lines.push(format!("{}: {}", config.decided_on, quote(&day)));
                }
                lines.push(format!("{}: {}", config.decision, quote(&rule)));
                lines.push(format!(
                    "{}: {}",
                    config.state,
                    self.state_of(&[&rule, &row.name])
                ));
                lines.push(format!(
                    "{}: {}",
                    config.notebook.origin,
                    quote(&format!("{}/{}", self.folder, found.rel))
                ));
                writes.push(self.notebook_write(&kind, &row.name, lines, (&rule, &found.rel)));
            }
        }
        if !writes.is_empty() {
            self.units.push(Unit {
                to: Vec::new(),
                label: "Reglas ya decididas".to_owned(),
                moves: Vec::new(),
                writes,
            });
        }
    }

    /// The state a decision has: decided, unless the words say it is only proposed.
    fn state_of(&self, texts: &[&str]) -> &str {
        let words = &self.kit.bring_in;
        let said = texts.iter().any(|text| {
            let text = text.to_lowercase();
            words
                .proposal_words
                .iter()
                .any(|word| text.contains(&word.to_lowercase()))
        });
        if said && !words.proposal_state.is_empty() {
            &words.proposal_state
        } else {
            "decidida"
        }
    }

    /// One entry of the notebook.
    fn notebook_write(
        &mut self,
        kind: &KindDef,
        title: &str,
        lines: Vec<String>,
        (body, source): (&str, &str),
    ) -> Write {
        let text = root_file(&RootSpec {
            kind: &kind.type_id,
            title,
            draft: false,
            lines,
            sources: Vec::new(),
            body,
        });
        let target = self
            .taken
            .unique(format!("{}/{}/{}.md", NOTEBOOK, kind.folder, slug(title)));
        Write {
            target: self.sp(&target),
            make: Make::Moved {
                text,
                source: self.sp(source),
                whole: false,
                claims: Vec::new(),
            },
        }
    }
}
