//! One line of the record, built from typed pieces so that free text has no way in.

use std::fmt::Write;

use super::clean;

/// The longest a line may be, in characters.
const LONGEST: usize = 2_000;

/// How bad it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// She did not get what she asked for, or something was lost on the way.
    Error,
    /// It went on another way.
    Warn,
    /// A landmark that makes sense of the rest.
    Info,
}

impl Level {
    pub(super) fn word(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN",
            Self::Info => "INFO",
        }
    }
}

/// What a line says after its time and level: an area, what in it, a stable code, ids and numbers,
/// and how long it took.
#[derive(Debug, Clone)]
pub struct Line {
    area: &'static str,
    what: String,
    code: Option<String>,
    fields: Vec<(&'static str, String)>,
    ms: Option<u64>,
}

impl Line {
    /// A line of `area` about `what`.
    #[must_use]
    pub fn new(area: &'static str, what: &'static str) -> Self {
        Self {
            area,
            what: what.to_owned(),
            code: None,
            fields: Vec::new(),
            ms: None,
        }
    }

    /// A line about something named at run time, such as a command: kept only if it is one plain word.
    #[must_use]
    pub fn named(area: &'static str, what: &str) -> Self {
        Self {
            what: clean::word(what),
            ..Self::new(area, "")
        }
    }

    /// Adds the stable code of what happened.
    #[must_use]
    pub fn code(mut self, code: &str) -> Self {
        self.code = Some(clean::word(code));
        self
    }

    /// Adds an id or a path: dropped when it does not look like one.
    #[must_use]
    pub fn id(mut self, key: &'static str, value: &str) -> Self {
        self.fields.push((key, clean::id(value)));
        self
    }

    /// Adds a word the program itself chose.
    #[must_use]
    pub fn word(mut self, key: &'static str, value: &'static str) -> Self {
        self.fields.push((key, value.to_owned()));
        self
    }

    /// Adds the reason of a refusal, which only the program's own literals may be.
    #[must_use]
    pub(super) fn why(mut self, reason: &'static str) -> Self {
        self.fields.push(("why", format!("\"{reason}\"")));
        self
    }

    /// Adds a number.
    #[must_use]
    pub fn num(mut self, key: &'static str, value: impl Into<i64>) -> Self {
        self.fields.push((key, value.into().to_string()));
        self
    }

    /// Adds text that `clean` has already made safe.
    pub(super) fn safe(mut self, key: &'static str, value: String) -> Self {
        self.fields.push((key, value));
        self
    }

    /// Adds how long it took.
    #[must_use]
    pub fn took(mut self, ms: u64) -> Self {
        self.ms = Some(ms);
        self
    }

    /// The line without its time, its level or its duration: what makes two lines the same one.
    pub(super) fn what_it_says(&self) -> String {
        let mut said = format!("{} {}", self.area, self.what);
        if let Some(code) = &self.code {
            let _ = write!(said, " · {code}");
        }
        if !self.fields.is_empty() {
            said.push_str(" ·");
            for (key, value) in &self.fields {
                let _ = write!(said, " {key}={value}");
            }
        }
        said
    }

    /// The line as it is written, without its end of line.
    pub(super) fn text(&self, when: &str, level: Level, times: u32) -> String {
        let mut text = format!("{when} {} {}", level.word(), self.what_it_says());
        if times > 1 {
            let _ = write!(text, " · {times} times in a minute");
        } else if let Some(ms) = self.ms {
            let _ = write!(text, " · {ms} ms");
        }
        text.chars()
            .filter(|character| !character.is_control())
            .take(LONGEST)
            .collect()
    }
}
