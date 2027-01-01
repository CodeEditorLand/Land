//! # Hosted::Regex::Cache: bounded precompiled regular expressions
//!
//! ## Contract
//!
//! - `Capacity::Const` is the hard upper bound on cached compiled patterns
//!   (`256`).
//! - `Fn(<Pattern>) -> Result<Arc<regex::Regex>, String>` returns the cached
//!   compiled expression, compiling on a miss and evicting the least recently
//!   used entry when the cache is full through `Hosted::Cache::Bounded`.
//!   Compile errors are returned and not cached.
//! - `Len::Fn() -> usize` reports the current entry count (`<= Capacity`);
//!   `Clear::Fn()` empties the cache.
//! - `MUST` recover a poisoned cache lock instead of panicking, and never hold
//!   the lock while matching text.
//!
//! ## Limits
//!
//! - Process-wide cache keyed by pattern text; bounded by entry count, not
//!   total pattern bytes. Callers matching very large generated patterns should
//!   compile once and reuse the `Arc`.

use std::sync::{Arc, LazyLock, Mutex};

use super::Compile;
use crate::Cache::Bounded;

/// Maximum number of compiled patterns kept in the shared cache.
pub const Capacity: usize = 256;

/// Process-wide cache state.
static Shared: LazyLock<
	Mutex<Bounded::CacheBounded<String, Arc<regex::Regex>>>,
> = LazyLock::new(|| Mutex::new(Bounded::CacheBounded::New(Capacity)));

/// Returns the cached compiled expression, compiling it on a miss.
pub fn Fn(Pattern: &str) -> Result<Arc<regex::Regex>, String> {
	let Key = Pattern.to_string();

	{
		let mut State =
			Shared.lock().unwrap_or_else(crate::Poison::Recover::Fn);

		if let Some(Existing) = State.Get(&Key) {
			return Ok(Existing);
		}
	}

	// Compile outside the lock: compilation is pure and two first callers may
	// both compile the same identical pattern.
	let Compiled = Arc::new(Compile::Fn(Pattern)?);

	let mut State = Shared.lock().unwrap_or_else(crate::Poison::Recover::Fn);

	if let Some(Existing) = State.Get(&Key) {
		return Ok(Existing);
	}

	State.Put(Key, Arc::clone(&Compiled));

	Ok(Compiled)
}

/// Number of compiled patterns currently cached.
pub fn Len() -> usize {
	Shared.lock().unwrap_or_else(crate::Poison::Recover::Fn).Len()
}

/// Empties the shared cache.
pub fn Clear() {
	Shared.lock().unwrap_or_else(crate::Poison::Recover::Fn).Clear();
}
