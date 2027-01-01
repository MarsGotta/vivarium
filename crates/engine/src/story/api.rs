//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

pub(crate) mod checks;
pub(crate) mod continuity;
pub(crate) mod dates;
pub(crate) mod discoveries;
pub(crate) mod health;
pub(crate) mod health_fix;
pub(crate) mod map_pins;
pub(crate) mod maps;
pub(crate) mod mentions;
pub(crate) mod metrics;
pub(crate) mod presence;
pub(crate) mod reads;
#[cfg(test)]
mod tests;
pub(crate) mod views;
pub(crate) mod where_we_are;
pub(crate) mod who_knows;
pub(crate) mod work_index;
