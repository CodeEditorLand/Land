//! # Hosted::Regex::Cache: bounded precompiled regular expressions
//!
//! ## Contract
//!
//! - `Capacity::Const` is the hard upper bound on cached compiled patterns
//!   (`256`).
//! - `Fn(<Pattern>) -> Result<Arc<regex::Regex>, String>` returns the cached
//!   compiled expression, compiling on a miss and evicting the least recently
//!   used entry when the cache is full. Compile errors are returned and not
//!   cached.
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

use std::{
	collections::{HashMap, VecDeque},
	sync::{Arc, LazyLock, Mutex},
};

use super::Compile;

/// Maximum number of compiled patterns kept in the shared cache.
pub const Capacity:usize = 256;

/// Bounded least-recently-used cache state.
struct State {

	Entries:HashMap<String, Arc<regex::Regex>>,

	Order:VecDeque<String>,
}

/// Process-wide cache state.
static Shared:LazyLock<Mutex<State>> = LazyLock::new(|| {
	Mutex::new(State { Entries:HashMap::new(), Order:VecDeque::new() })
});

/// Returns the cached compiled expression, compiling it on a miss.
pub fn Fn(Pattern:&str) -> Result<Arc<regex::Regex>, String> {

	{
		let mut State =
			Shared.lock().unwrap_or_else(crate::Poison::Recover::Fn);

		if let Some(Existing) = State.Entries.get(Pattern).cloned() {
			if let Some(Position) =
				State.Order.iter().position(|Each| Each == Pattern)

			{
				if let Some(Touched) = State.Order.remove(Position) {
					State.Order.push_back(Touched);
				}
			}

			return Ok(Existing);
		}
	}

	// Compile outside the lock: compilation is pure and two first callers may
	// both compile the same identical pattern.
	let Compiled = Arc::new(Compile::Fn(Pattern)?);

	let mut State = Shared.lock().unwrap_or_else(crate::Poison::Recover::Fn);

	if let Some(Existing) = State.Entries.get(Pattern).cloned() {
		return Ok(Existing);
	}

	while State.Entries.len() >= Capacity {
		match State.Order.pop_front() {
			Some(Oldest) => {
				State.Entries.remove(&Oldest);
			},

			None => break,
		}
	}

	State.Entries.insert(Pattern.to_string(), Arc::clone(&Compiled));

	State.Order.push_back(Pattern.to_string());

	Ok(Compiled)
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
