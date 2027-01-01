//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

pub(crate) mod norm;
pub(crate) mod sound;
pub(crate) mod spelling;
#[cfg(test)]
mod tests;
pub(crate) mod tools;
