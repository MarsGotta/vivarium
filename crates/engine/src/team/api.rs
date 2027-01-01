//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

pub(crate) mod agent;
pub(crate) mod card_undo;
pub(crate) mod chat;
pub(crate) mod connection;
pub(crate) mod conversation_note;
pub(crate) mod cycle;
pub(crate) mod discussion;
pub(crate) mod drafts;
pub(crate) mod propagation;
pub(crate) mod proposed_changes;
pub(crate) mod proposed_passage;
pub(crate) mod proposed_settings;
pub(crate) mod queue;
pub(crate) mod readings;
pub(crate) mod room;
pub(crate) mod runs;
pub(crate) mod second_reading;
pub(crate) mod service;
pub(crate) mod skills;
#[cfg(test)]
pub(crate) mod tests;
pub(crate) mod tray;
pub(crate) mod view_marks;
