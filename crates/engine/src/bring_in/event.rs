//! What bringing a folder in tells the windows.

#[derive(Debug, Clone)]
pub enum BringInEvent {
    /// The conversion of a folder being brought in made progress, ended or was undone.
    Migration(String),
}
