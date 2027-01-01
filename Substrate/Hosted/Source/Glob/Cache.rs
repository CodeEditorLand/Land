//! # Hosted::Glob::Cache: bounded precompiled wildcard patterns
//!
//! ## Contract
//!
//! - `Capacity::Const` is the hard upper bound on cached compiled patterns
//!   (`256`).
//! - `Fn(<Pattern>, <Escaped>) -> Arc<Compile::Pattern>` returns the cached
//!   compiled pattern, compiling on a miss and evicting the least recently used
//!   entry when the cache is full through `Hosted::Cache::Bounded`.
//! - `Len::Fn() -> usize` reports the current entry count (`<= Capacity`);
//!   `Clear::Fn()` empties the cache.
//! - `MUST` recover a poisoned cache lock instead of panicking, and never hold
//!   the lock while matching text.
//!
//! ## Limits
//!
//! - Process-wide cache keyed by `(Escaped, Pattern)`; patterns are small and
//!   the entry count is bounded, not the total pattern byte length. Callers
//!   matching very large generated patterns should compile once themselves.

use std::sync::{Arc, LazyLock, Mutex};

use super::Compile;
use crate::Cache::Bounded;

/// Maximum number of compiled patterns kept in the shared cache.
pub const Capacity: usize = 256;

/// Cache key: escape mode plus the raw pattern text.
type Key = (bool, String);

/// Process-wide cache state.
static Shared: LazyLock<
	Mutex<Bounded::CacheBounded<Key, Arc<Compile::Pattern>>>,
> = LazyLock::new(|| Mutex::new(Bounded::CacheBounded::New(Capacity)));

/// Returns the cached compiled pattern, compiling it on a miss.
pub fn Fn(Pattern: &str, Escaped: bool) -> Arc<Compile::Pattern> {
	let Key = (Escaped, Pattern.to_string());

	{
		let mut State =
			Shared.lock().unwrap_or_else(crate::Poison::Recover::Fn);

		if let Some(Existing) = State.Get(&Key) {
			return Existing;
		}
	}

	// Compile outside the lock: compilation is pure and two first callers may
	// both compile the same identical pattern.
	let Compiled = Arc::new(Compile::Fn(Pattern, Escaped));

	let mut State = Shared.lock().unwrap_or_else(crate::Poison::Recover::Fn);

	if let Some(Existing) = State.Get(&Key) {
		return Existing;
	}

	State.Put(Key, Arc::clone(&Compiled));

	Compiled
}

/// Number of compiled patterns currently cached.
pub fn Len() -> usize {
	Shared.lock().unwrap_or_else(crate::Poison::Recover::Fn).Len()
}

/// Empties the shared cache.
pub fn Clear() {
	Shared.lock().unwrap_or_else(crate::Poison::Recover::Fn).Clear();
}
