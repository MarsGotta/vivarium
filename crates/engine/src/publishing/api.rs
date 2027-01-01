//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

pub(crate) mod book;
pub(crate) mod deliveries;
pub(crate) mod publication;
pub(crate) mod publish;
#[cfg(test)]
mod tests;
