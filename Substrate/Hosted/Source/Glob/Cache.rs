//! # Hosted::Glob::Cache: bounded precompiled wildcard patterns
//!
//! ## Contract
//!
//! - `Capacity::Const` is the hard upper bound on cached compiled patterns
//!   (`256`).
//! - `Fn(<Pattern>, <Escaped>) -> Arc<Compile::Pattern>` returns the cached
//!   compiled pattern, compiling on a miss and evicting the least recently used
//!   entry when the cache is full.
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

use std::{
	collections::{HashMap, VecDeque},
	sync::{Arc, LazyLock, Mutex},
};

use super::Compile;

/// Maximum number of compiled patterns kept in the shared cache.
pub const Capacity:usize = 256;

/// Cache key: escape mode plus the raw pattern text.
type Key = (bool, String);

/// Bounded least-recently-used cache state.
struct State {

	Entries:HashMap<Key, Arc<Compile::Pattern>>,

	Order:VecDeque<Key>,
}

/// Process-wide cache state.
static Shared:LazyLock<Mutex<State>> = LazyLock::new(|| {
	Mutex::new(State { Entries:HashMap::new(), Order:VecDeque::new() })
});

/// Returns the cached compiled pattern, compiling it on a miss.
pub fn Fn(Pattern:&str, Escaped:bool) -> Arc<Compile::Pattern> {

	let Key = (Escaped, Pattern.to_string());

	{
		let mut State =
			Shared.lock().unwrap_or_else(crate::Poison::Recover::Fn);

		if let Some(Existing) = State.Entries.get(&Key).cloned() {
			if let Some(Position) =
				State.Order.iter().position(|Each| Each == &Key)

			{
				if let Some(Touched) = State.Order.remove(Position) {
					State.Order.push_back(Touched);
				}
			}

			return Existing;
		}
	}

	// Compile outside the lock: compilation is pure and two first callers may
	// both compile the same identical pattern.
	let Compiled = Arc::new(Compile::Fn(Pattern, Escaped));

	let mut State = Shared.lock().unwrap_or_else(crate::Poison::Recover::Fn);

	if let Some(Existing) = State.Entries.get(&Key).cloned() {
		return Existing;
	}

	while State.Entries.len() >= Capacity {
		match State.Order.pop_front() {
			Some(Oldest) => {
				State.Entries.remove(&Oldest);
			},

			None => break,
		}
	}

	State.Entries.insert(Key.clone(), Arc::clone(&Compiled));

	State.Order.push_back(Key);

	Compiled
}

/// Number of compiled patterns currently cached.
pub fn Len() -> usize {

	Shared.lock().unwrap_or_else(crate::Poison::Recover::Fn).Entries.len()
}

/// Empties the shared cache.
pub fn Clear() {

	let mut State = Shared.lock().unwrap_or_else(crate::Poison::Recover::Fn);

	State.Entries.clear();

	State.Order.clear();
}
