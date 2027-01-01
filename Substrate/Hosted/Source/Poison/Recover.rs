//! # Hosted::Poison::Recover: recover a poisoned lock guard

/// Returns the guard carried by a poisoned lock error.
///
/// Pass as `unwrap_or_else(Hosted::Poison::Recover::Fn)` on a `Mutex::lock`,
/// `RwLock::read` or `RwLock::write` result.
pub fn Fn<T>(Poisoned: std::sync::PoisonError<T>) -> T { Poisoned.into_inner() }
