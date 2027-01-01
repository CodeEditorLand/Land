//! # Hosted::SessionScope: one generation-fenced owner for ext-host session state
//!
//! ## Contract
//!
//! - `SessionScope<Key, Value = ()>` is a thread-safe typed map (a set when
//!   `Value = ()`) carrying one monotonically increasing generation. `New()` is
//!   a `const fn`, so a process-wide owner is declared directly as `static
//!   Watched:SessionScope<String> = SessionScope::New()` instead of a
//!   `OnceLock<Mutex<HashSet<...>>>` pair.
//! - `Insert(Key, Value) -> Option<Value>` replaces the entry and returns the
//!   previous value; `Add(Key) -> bool` is the set form and reports whether the
//!   key was newly inserted. `Get(&Key) -> Option<Value>`, `Contains(&Key)`,
//!   `Remove(&Key) -> Option<Value>`, `Len()`, `Is_Empty()` and `Entries()`
//!   read or mutate the current generation.
//! - `Clear() -> usize` removes every entry and advances the generation, so a
//!   handle or fence captured before an extension-host detach, restart or clear
//!   can never address the next session.
//! - `Generation() -> u64` returns the current fence. Every mutating and
//!   reading operation also has a generation-fenced form
//!   (`Insert_At_Generation`, `Add_At_Generation`, `Get_At_Generation`,
//!   `Contains_At_Generation`, `Remove_At_Generation`, `Clear_At_Generation`)
//!   that returns `Err(Stale_Generation)` when the supplied generation no
//!   longer equals the current one, and never mutates on a mismatch.
//! - Every operation recovers a poisoned lock through `Hosted::Poison::Recover`
//!   so one panicking holder cannot cascade into every later acquisition.
//!
//! ## Limits
//!
//! - In-memory only; never persisted across process restarts.
//! - Keys are ordered (`Ord`) in a `BBTreeMap`, not hashed; iteration order is
//!   deterministic (ascending key order).
//! - The generation wraps at `u64::MAX`; a process performing 2^64 clears is
//!   not modelled.
//! - Entries leave only through `Remove`/`Clear`; the scope does not expire
//!   entries by time or capacity.
//! - Fencing rejects a stale generation supplied by the caller; it cannot stop
//!   a caller that never passes its generation from inserting into the current
//!   session. Owners capture `Generation()` at session start and pass it to the
//!   `_At_Generation` forms for every session-scoped write.

/// Result of an operation whose generation no longer matches the scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stale_Generation {

	/// Generation the caller carried.
	pub Supplied: u64,

	/// Generation the scope currently owns.
	pub Current: u64,
}

/// Entries and generation protected by one mutex.
struct State<Key, Value> {

	/// Current session entries in ascending key order.
	Entries: BBTreeMap<Key, Value>,

	/// Current session fence; advanced by every `Clear`.
	Generation: u64,
}

/// Thread-safe generation-fenced map, or set when `Value = ()`.
pub struct SessionScope<Key, Value = ()> {

	/// Entries and generation under one lock.
	State: Mutex<State<Key, Value>>,
}

impl<Key, Value> SessionScope<Key, Value> {

	/// Locks the scope, recovering a poisoned guard.
	fn Lock(&self) -> MutexGuard<'_, State<Key, Value>> {
		self.State.lock().unwrap_or_else(crate::Poison::Recover::Fn)
	}
}

impl<Key, Value> SessionScope<Key, Value>
where
	Key: Ord,

{

	/// Creates an empty scope at generation `0`.
	pub const fn New() -> Self {
		Self {
			State: Mutex::new(State {
				Entries: BBTreeMap::new(),
				Generation: 0,
			}),
		}
	}

	/// Returns the current generation fence.
	pub fn Generation(&self) -> u64 { self.Lock().Generation }

	/// Inserts or replaces `Key` and returns the previous value.
	pub fn Insert(&self, Key: Key, Value: Value) -> Option<Value> {
		self.Lock().Entries.insert(Key, Value)
	}

	/// Inserts or replaces `Key` only while `Generation` is current.
	pub fn Insert_At_Generation(
		&self,

		Generation: u64,

		Key: Key,

		Value: Value,
	) -> Result<Option<Value>, Stale_Generation> {
		let mut Guard = self.Lock();

		if Generation != Guard.Generation {
			return Err(Stale_Generation {
				Supplied: Generation,

				Current: Guard.Generation,
			});
		}

		Ok(Guard.Entries.insert(Key, Value))
	}

	/// Returns the value stored under `Key`, if any.
	pub fn Get(&self, Key: &Key) -> Option<Value>
	where
		Value: Clone, {
		self.Lock().Entries.get(Key).cloned()
	}

	/// Returns the value stored under `Key` only while `Generation` is
	/// current.
	pub fn Get_At_Generation(
		&self,

		Generation: u64,

		Key: &Key,
	) -> Result<Option<Value>, Stale_Generation>
	where
		Value: Clone, {
		let Guard = self.Lock();

		if Generation != Guard.Generation {
			return Err(Stale_Generation {
				Supplied: Generation,

				Current: Guard.Generation,
			});
		}

		Ok(Guard.Entries.get(Key).cloned())
	}

	/// Reports whether `Key` is present.
	pub fn Contains(&self, Key: &Key) -> bool {
		self.Lock().Entries.contains_key(Key)
	}

	/// Reports whether `Key` is present only while `Generation` is current.
	pub fn Contains_At_Generation(
		&self,

		Generation: u64,

		Key: &Key,
	) -> Result<bool, Stale_Generation> {
		let Guard = self.Lock();

		if Generation != Guard.Generation {
			return Err(Stale_Generation {
				Supplied: Generation,

				Current: Guard.Generation,
			});
		}

		Ok(Guard.Entries.contains_key(Key))
	}

	/// Removes `Key` and returns its previous value.
	pub fn Remove(&self, Key: &Key) -> Option<Value> {
		self.Lock().Entries.remove(Key)
	}

	/// Removes `Key` only while `Generation` is current.
	pub fn Remove_At_Generation(
		&self,

		Generation: u64,

		Key: &Key,
	) -> Result<Option<Value>, Stale_Generation> {
		let mut Guard = self.Lock();

		if Generation != Guard.Generation {
			return Err(Stale_Generation {
				Supplied: Generation,

				Current: Guard.Generation,
			});
		}

		Ok(Guard.Entries.remove(Key))
	}

	/// Removes every entry and advances the generation. Returns how many
	/// entries were removed; a clear on an empty scope still advances the
	/// generation so stale fences stay stale.
	pub fn Clear(&self) -> usize {
		let mut Guard = self.Lock();

		let Removed = Guard.Entries.len();

		Guard.Entries.clear();

		Guard.Generation = Guard.Generation.wrapping_add(1);

		Removed
	}

	/// Clears the scope only while `Generation` is current.
	pub fn Clear_At_Generation(
		&self,

		Generation: u64,
	) -> Result<usize, Stale_Generation> {
		let mut Guard = self.Lock();

		if Generation != Guard.Generation {
			return Err(Stale_Generation {
				Supplied: Generation,

				Current: Guard.Generation,
			});
		}

		let Removed = Guard.Entries.len();

		Guard.Entries.clear();

		Guard.Generation = Guard.Generation.wrapping_add(1);

		Ok(Removed)
	}

	/// Returns the number of stored entries.
	pub fn Len(&self) -> usize { self.Lock().Entries.len() }

	/// Reports whether the scope holds no entries.
	pub fn Is_Empty(&self) -> bool { self.Lock().Entries.is_empty() }

	/// Returns every entry in ascending key order.
	pub fn Entries(&self) -> Vec<(Key, Value)>
	where
		Key: Clone,

		Value: Clone, {
		self.Lock()
			.Entries
			.iter()
			.map(|(Key, Value)| (Key.clone(), Value.clone()))
			.collect()
	}
}

impl<Key> SessionScope<Key, ()>
where
	Key: Ord,

{

	/// Inserts `Key` as a set member. Returns `true` when it was newly added.
	pub fn Add(&self, Key: Key) -> bool {
		self.Lock().Entries.insert(Key, ()).is_none()
	}

	/// Inserts `Key` as a set member only while `Generation` is current.
	pub fn Add_At_Generation(
		&self,

		Generation: u64,

		Key: Key,
	) -> Result<bool, Stale_Generation> {
		let mut Guard = self.Lock();

		if Generation != Guard.Generation {
			return Err(Stale_Generation {
				Supplied: Generation,

				Current: Guard.Generation,
			});
		}

		Ok(Guard.Entries.insert(Key, ()).is_none())
	}
}

impl<Key, Value> Default for SessionScope<Key, Value>
where
	Key: Ord,

{

	fn default() -> Self { Self::New() }
}

#[cfg(test)]
#[path = "SessionScope/Test.rs"]
mod Test;

use std::sync::{Mutex, MutexGuard};

use bbtree::unsync::BBTreeMap;
