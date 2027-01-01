//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

pub(crate) mod decisions;
pub(crate) mod entries;
pub(crate) mod marks;
pub(crate) mod notes;
#[cfg(test)]
pub(crate) mod tests;
