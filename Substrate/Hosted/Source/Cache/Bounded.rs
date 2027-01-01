//! # Hosted::Cache::Bounded: one bounded least-recently-used memo
//!
//! ## Contract
//!
//! - `Struct<Key, Value>`: a process-local bounded least-recently-used memo
//!   with a fixed entry capacity (`>= 1`).
//! - `New(<Capacity>)`: creates an empty memo; `Capacity()` returns the bound.
//! - `Get(<Key>) -> Option<Value>`: returns a clone of the value and marks the
//!   entry most recently used.
//! - `Put(<Key>, <Value>)`: inserts or replaces an entry, marks it most
//!   recently used and evicts the least recently used entry when full.
//! - `Len() -> usize` reports the entry count (`<= Capacity`); `Clear()`
//!   empties the memo; `Is_Empty()` reports whether it holds no entries.
//! - `MUST` keep one ordered entry map plus one tick-ordered key index over
//!   `bbtree::unsync::BBTreeMap`, never a second map copy.
//!
//! ## Limits
//!
//! - Single-threaded value: callers hold it behind their own lock and recover a
//!   poisoned lock through `Hosted::Poison::Recover`.
//! - Bounded by entry count, not by key or value bytes.

use bbtree::unsync::BBTreeMap;

/// A bounded least-recently-used memo.
pub struct CacheBounded<Key: Ord, Value> {
	Capacity: usize,

	Entries: BBTreeMap<Key, (u64, Value)>,

	Order: BBTreeMap<u64, Key>,

	Tick: u64,
}

impl<Key: Ord + Clone, Value: Clone> CacheBounded<Key, Value> {
	/// Create an empty memo bounded to `Capacity` entries (at least one).
	pub fn New(Capacity: usize) -> Self {
		CacheBounded {
			Capacity: Capacity.max(1),

			Entries: BBTreeMap::new(),

			Order: BBTreeMap::new(),

			Tick: 0,
		}
	}

	/// The hard entry bound.
	pub fn Capacity(&self) -> usize { self.Capacity }

	/// Current entry count.
	pub fn Len(&self) -> usize { self.Entries.len() }

	/// Whether the memo holds no entries.
	pub fn Is_Empty(&self) -> bool { self.Entries.is_empty() }

	/// Empties the memo.
	pub fn Clear(&mut self) {
		self.Entries.clear();

		self.Order.clear();
	}

	/// Return a clone of the cached value and mark its entry most recently
	/// used.
	pub fn Get(&mut self, Key: &Key) -> Option<Value> {
		let (Old, Value) = self.Entries.get(Key).cloned()?;

		self.Order.remove(&Old);

		let Tick = self.Next_Tick();

		self.Order.insert(Tick, Key.clone());

		self.Entries.insert(Key.clone(), (Tick, Value.clone()));

		Some(Value)
	}

	/// Insert or replace one entry and mark it most recently used.
	pub fn Put(&mut self, Key: Key, Value: Value) {
		if let Some((Old, _)) = self.Entries.remove(&Key) {
			self.Order.remove(&Old);
		}

		while self.Entries.len() >= self.Capacity {
			let Some((_, Oldest)) = self.Order.pop_first() else {
				break;
			};

			self.Entries.remove(&Oldest);
		}

		let Tick = self.Next_Tick();

		self.Order.insert(Tick, Key.clone());

		self.Entries.insert(Key, (Tick, Value));
	}

	fn Next_Tick(&mut self) -> u64 {
		self.Tick = self.Tick.wrapping_add(1);

		self.Tick
	}
}

#[cfg(test)]
mod Test {
	use super::CacheBounded;

	/// Access refreshes recency, eviction removes the least recently used
	/// entry, and the map never exceeds its clamped capacity.
	#[test]
	fn Evict_Least_Recently_Used_And_Bound_Entries() {
		let mut Memo: CacheBounded<String, u32> = CacheBounded::New(2);

		Memo.Put(String::from("a"), 1);

		Memo.Put(String::from("b"), 2);

		assert_eq!(Memo.Get(&String::from("a")), Some(1));

		Memo.Put(String::from("c"), 3);

		assert!(Memo.Len() <= Memo.Capacity());

		assert_eq!(Memo.Len(), 2);

		assert_eq!(Memo.Get(&String::from("a")), Some(1));

		assert_eq!(Memo.Get(&String::from("b")), None);

		assert_eq!(Memo.Get(&String::from("c")), Some(3));
	}

	/// Replacing an existing key keeps the entry count and its value; clear
	/// removes every entry so later reads report absence.
	#[test]
	fn Replace_By_Key_Without_Evicting_And_Clear_To_Absence() {
		let mut Memo: CacheBounded<String, u32> = CacheBounded::New(2);

		Memo.Put(String::from("a"), 1);

		Memo.Put(String::from("b"), 2);

		Memo.Put(String::from("a"), 9);

		assert_eq!(Memo.Len(), 2);

		assert_eq!(Memo.Get(&String::from("a")), Some(9));

		assert_eq!(Memo.Get(&String::from("b")), Some(2));

		Memo.Clear();

		assert!(Memo.Is_Empty());

		assert_eq!(Memo.Get(&String::from("a")), None);
	}

	/// Capacity clamps to at least one, so one entry is always retained.
	#[test]
	fn Clamp_Capacity_To_At_Least_One() {
		let mut Memo: CacheBounded<String, u32> = CacheBounded::New(0);

		assert_eq!(Memo.Capacity(), 1);

		Memo.Put(String::from("a"), 1);

		Memo.Put(String::from("b"), 2);

		assert_eq!(Memo.Len(), 1);

		assert_eq!(Memo.Get(&String::from("b")), Some(2));
	}
}
