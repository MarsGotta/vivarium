//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

pub(crate) mod host;
pub(crate) mod notes;
pub(crate) mod outbox;
pub(crate) mod rounds;
pub(crate) mod space;
#[cfg(test)]
pub(crate) mod tests;
