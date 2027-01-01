//! A lock is taken even when the thread that held it before went down.

use std::sync::{Mutex, MutexGuard, PoisonError};

pub(crate) fn lock<T>(state: &Mutex<T>) -> MutexGuard<'_, T> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}
