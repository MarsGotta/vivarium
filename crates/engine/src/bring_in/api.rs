//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

#[cfg(test)]
mod harness;
pub(crate) mod migration;
pub(crate) mod space_plan;
#[cfg(test)]
pub(crate) mod tests;
