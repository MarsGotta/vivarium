//! What macOS does for the app and the engine: keys, the Trash, spelling, opening an address or a folder, and the name of this Mac.
//! Vivarium's desktop app is only for macOS, so none of it has a stand-in for another system. main.rs hands the engine what it asks.

pub(crate) mod cloud_keys;
pub(crate) mod device;
pub(crate) mod finder;
pub(crate) mod spelling;
pub(crate) mod trash;
