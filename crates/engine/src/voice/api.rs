//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

pub(crate) mod preferences;
pub(crate) mod style;
#[cfg(test)]
mod tests;
pub(crate) mod traits;
pub(crate) mod written;
