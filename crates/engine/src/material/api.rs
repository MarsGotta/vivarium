//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

pub(crate) mod canon;
#[cfg(test)]
pub(crate) mod tests;
pub(crate) mod things;
