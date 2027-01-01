//! What the space tells every window: what was chosen for all of it.

use crate::library::settings::TextSettings;
use crate::library::space::Appearance;

#[derive(Debug, Clone)]
pub enum LibraryEvent {
    /// The space's appearance was chosen: every window takes it at once.
    Appearance(Appearance),
    /// The text's font, width or size was chosen: every window applies it at once.
    Text(TextSettings),
    /// Another folder became the author space.
    Space,
}
