//! What the story tells the windows: what they show of it has to be read again.

#[derive(Debug, Clone)]
pub enum StoryEvent {
    /// The names, aliases or dismissals used by the open work changed.
    MentionRules(String),
    /// A source of the open work's graph changed on disk.
    Graph(String),
    /// Something the readings of the whole work come from changed on disk: the health, the metrics and the story's checks.
    Readings(String),
}
