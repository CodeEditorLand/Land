//! # Hosted::Object::Registry: one ordered ownership ledger
//!
//! ## Contract
//!
//! - `Registry<Value = ()>`: a thread-safe ordered ledger keyed by `Key {
//!   Family, ID }`. Every operation recovers a poisoned lock through
//!   `Hosted::Poison::Recover`.
//! - `Register`: exclusive registration; an already-owned key is refused with
//!   `Rejection::Duplicate` and increments `Duplicates_Refused`.
//! - `Upsert`: first registration or same-owner value replacement; a different
//!   owner is refused with `Rejection::Duplicate` and counted.
//! - `Update`: same-owner value replacement of a registered object; an unknown
//!   key is `Rejection::Unknown` and a non-owner is `Rejection::Not_Owner`.
//! - `Dispose`: removes only when the supplied owner matches; returns the
//!   removed entry. `Dispose_Owner` removes every object of one owner.
//! - `Attach_Dom`/`Detach_Dom`: associate one unique DOM handle with the
//!   object; a handle already owned by another object is
//!   `Rejection::Dom_Conflict`. `Audit_Dom(Observed)` compares observed DOM
//!   handles with registered associations and returns `Dom_Audit`.
//! - `Get`, `Contains`, `Owner_Of`, `Dom_Handle_Of`, `Entries`, `Len`,
//!   `Is_Empty`, `Count_For_Owner`, `Count_For_Family` and `Counters` read the
//!   ledger without mutating ownership.
//! - `Clear` removes every entry and DOM association; the sequence counter
//!   keeps increasing so a later registration is a new instance.
//!
//! ## Limits
//!
//! - In-memory only; payload values are cloned on reads (`Get`/`Entries`).
//! - The registry does not expire entries; owners dispose or clear them.

use std::sync::{Mutex, MutexGuard};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{
	Dom::{Audit as Dom_Audit, Handle_Is_Valid},
	Entry::{Counters, Entry, Receipt},
	Key::{Family_Is_Valid, ID_Is_Valid, Key},
	Owner::Owner,
	Rejection::Rejection,
};

/// Entries, DOM associations, sequence and counters protected by one mutex.
#[derive(Debug)]
struct State<Value> {
	/// Owned objects in ascending key order.
	Entries: BBTreeMap<Key, Entry<Value>>,

	/// DOM handle to owning key.
	Dom: BBTreeMap<String, Key>,

	/// Last issued registration instance sequence.
	Next_Sequence: u64,

	/// Lifetime counters.
	Counters: Counters,
}

/// One ordered, thread-safe per-object ownership ledger.
#[derive(Debug)]
pub struct Registry<Value = ()> {
	/// Ledger state under one lock.
	State: Mutex<State<Value>>,
}

impl<Value> Registry<Value> {
	/// Creates an empty ledger.
	pub const fn New() -> Self {
		Self {
			State: Mutex::new(State {
				Entries: BBTreeMap::new(),

				Dom: BBTreeMap::new(),

				Next_Sequence: 0,

				Counters: Counters {
					Registrations: 0,

					Updates: 0,

					Disposals: 0,

					Duplicates_Refused: 0,

					Orphans_Detected: 0,
				},
			}),
		}
	}

	/// Locks the ledger, recovering a poisoned guard.
	fn Lock(&self) -> MutexGuard<'_, State<Value>> {
		self.State.lock().unwrap_or_else(crate::Poison::Recover::Fn)
	}

	/// Validates the key, returning the typed refusal on failure.
	fn Valid_Key(Family: &str, ID: &str) -> Result<Key, Rejection> {
		let Key = Key::New(Family, ID);

		if Key.Is_Valid() {
			return Ok(Key);
		}

		Err(Rejection::Invalid_Key {
			Family: Family.to_string(),

			ID: ID.to_string(),

			Reason: if !Family_Is_Valid(Family) {
				"family must be a non-empty lowercase kebab slug"
			} else if !ID_Is_Valid(ID) {
				"id must be non-empty printable text without path separators"
			} else {
				"invalid key"
			},
		})
	}

	/// Validates the owner, returning the typed refusal on failure.
	fn Valid_Owner(Owner: &Owner) -> Result<(), Rejection> {
		if Owner.Is_Valid() {
			return Ok(());
		}

		Err(Rejection::Invalid_Owner { Owner: Owner.As_Str().to_string() })
	}

	/// Registers a new object exclusively.
	///
	/// # Errors
	///
	/// Returns `Rejection::Duplicate` when the key is already owned and
	/// `Rejection::Invalid_Key`/`Rejection::Invalid_Owner` for malformed input.
	pub fn Register(
		&self,

		Family: &str,

		ID: &str,

		Owner: Owner,

		Value: Value,
	) -> Result<Receipt, Rejection> {
		let Key = Self::Valid_Key(Family, ID)?;

		Self::Valid_Owner(&Owner)?;

		let mut Guard = self.Lock();

		let State = &mut *Guard;

		if let Some(Existing) = State.Entries.get(&Key) {
			State.Counters.Duplicates_Refused += 1;

			return Err(Rejection::Duplicate {
				Family: Family.to_string(),

				ID: ID.to_string(),

				Existing_Owner: Existing.Owner.As_Str().to_string(),

				Attempting_Owner: Owner.As_Str().to_string(),
			});
		}

		State.Next_Sequence = State.Next_Sequence.wrapping_add(1);

		let Sequence = State.Next_Sequence;

		State.Entries.insert(
			Key.clone(),
			Entry {
				Key: Key.clone(),

				Owner: Owner.clone(),

				Value,

				Dom_Handle: None,

				Sequence,
			},
		);

		State.Counters.Registrations += 1;

		Ok(Receipt { Key, Owner, Sequence, Created: true })
	}

	/// Registers the object or replaces the value of the same owner.
	///
	/// # Errors
	///
	/// Returns `Rejection::Duplicate` when another owner already owns the key
	/// and `Rejection::Invalid_Key`/`Rejection::Invalid_Owner` for malformed
	/// input.
	pub fn Upsert(
		&self,

		Family: &str,

		ID: &str,

		Owner: Owner,

		Value: Value,
	) -> Result<Receipt, Rejection> {
		let Key = Self::Valid_Key(Family, ID)?;

		Self::Valid_Owner(&Owner)?;

		let mut Guard = self.Lock();

		let State = &mut *Guard;

		if let Some(Existing) = State.Entries.get_mut(&Key) {
			if Existing.Owner != Owner {
				let Existing_Owner = Existing.Owner.As_Str().to_string();

				State.Counters.Duplicates_Refused += 1;

				return Err(Rejection::Duplicate {
					Family: Family.to_string(),

					ID: ID.to_string(),

					Existing_Owner,

					Attempting_Owner: Owner.As_Str().to_string(),
				});
			}

			Existing.Value = Value;

			let Sequence = Existing.Sequence;

			State.Counters.Updates += 1;

			return Ok(Receipt { Key, Owner, Sequence, Created: false });
		}

		State.Next_Sequence = State.Next_Sequence.wrapping_add(1);

		let Sequence = State.Next_Sequence;

		State.Entries.insert(
			Key.clone(),
			Entry {
				Key: Key.clone(),

				Owner: Owner.clone(),

				Value,

				Dom_Handle: None,

				Sequence,
			},
		);

		State.Counters.Registrations += 1;

		Ok(Receipt { Key, Owner, Sequence, Created: true })
	}

	/// Replaces the value of a registered object owned by `Owner`.
	///
	/// # Errors
	///
	/// Returns `Rejection::Unknown` for an unregistered key and
	/// `Rejection::Not_Owner` when another owner owns the key.
	pub fn Update(
		&self,

		Family: &str,

		ID: &str,

		Owner: &Owner,

		Value: Value,
	) -> Result<Receipt, Rejection> {
		let Key = Self::Valid_Key(Family, ID)?;

		Self::Valid_Owner(Owner)?;

		let mut Guard = self.Lock();

		let State = &mut *Guard;

		let Existing = match State.Entries.get_mut(&Key) {
			Some(Existing) => Existing,

			None => {
				return Err(Rejection::Unknown {
					Family: Family.to_string(),

					ID: ID.to_string(),
				});
			},
		};

		if &Existing.Owner != Owner {
			let Existing_Owner = Existing.Owner.As_Str().to_string();

			return Err(Rejection::Not_Owner {
				Family: Family.to_string(),

				ID: ID.to_string(),

				Existing_Owner,

				Attempting_Owner: Owner.As_Str().to_string(),
			});
		}

		Existing.Value = Value;

		let Sequence = Existing.Sequence;

		State.Counters.Updates += 1;

		Ok(Receipt { Key, Owner: Owner.clone(), Sequence, Created: false })
	}

	/// Removes a registered object when `Owner` is its owner.
	///
	/// # Errors
	///
	/// Returns `Rejection::Unknown` for an unregistered key and
	/// `Rejection::Not_Owner` when another owner owns the key.
	pub fn Dispose(
		&self,

		Family: &str,

		ID: &str,

		Owner: &Owner,
	) -> Result<Entry<Value>, Rejection> {
		let Key = Self::Valid_Key(Family, ID)?;

		Self::Valid_Owner(Owner)?;

		let mut Guard = self.Lock();

		let State = &mut *Guard;

		match State.Entries.get(&Key) {
			Some(Existing) if &Existing.Owner == Owner => {},

			Some(Existing) => {
				return Err(Rejection::Not_Owner {
					Family: Family.to_string(),

					ID: ID.to_string(),

					Existing_Owner: Existing.Owner.As_Str().to_string(),

					Attempting_Owner: Owner.As_Str().to_string(),
				});
			},

			None => {
				return Err(Rejection::Unknown {
					Family: Family.to_string(),

					ID: ID.to_string(),
				});
			},
		}

		let Removed = match State.Entries.remove(&Key) {
			Some(Removed) => Removed,

			None => {
				return Err(Rejection::Unknown {
					Family: Family.to_string(),

					ID: ID.to_string(),
				});
			},
		};

		if let Some(Handle) = &Removed.Dom_Handle {
			State.Dom.remove(Handle);
		}

		State.Counters.Disposals += 1;

		Ok(Removed)
	}

	/// Removes every object owned by `Owner`; returns how many were removed.
	pub fn Dispose_Owner(&self, Owner: &Owner) -> usize {
		let mut Guard = self.Lock();

		let State = &mut *Guard;

		let Keys: Vec<Key> = State
			.Entries
			.iter()
			.filter(|(_, Entry)| &Entry.Owner == Owner)
			.map(|(Key, _)| Key.clone())
			.collect();

		let mut Removed = 0usize;

		for Key in Keys {
			if let Some(Entry) = State.Entries.remove(&Key) {
				if let Some(Handle) = &Entry.Dom_Handle {
					State.Dom.remove(Handle);
				}

				Removed += 1;
			}
		}

		State.Counters.Disposals += Removed as u64;

		Removed
	}

	/// Removes every entry and DOM association; returns how many were removed.
	pub fn Clear(&self) -> usize {
		let mut Guard = self.Lock();

		let State = &mut *Guard;

		let Removed = State.Entries.len();

		State.Entries.clear();

		State.Dom.clear();

		State.Counters.Disposals += Removed as u64;

		Removed
	}

	/// Associates a unique DOM handle with a registered object.
	///
	/// # Errors
	///
	/// Returns `Rejection::Unknown`, `Rejection::Not_Owner`,
	/// `Rejection::Dom_Conflict` or `Rejection::Invalid_Dom`.
	pub fn Attach_Dom(
		&self,

		Family: &str,

		ID: &str,

		Owner: &Owner,

		Handle: &str,
	) -> Result<(), Rejection> {
		let Key = Self::Valid_Key(Family, ID)?;

		Self::Valid_Owner(Owner)?;

		if !Handle_Is_Valid(Handle) {
			return Err(Rejection::Invalid_Dom {
				Handle: Handle.to_string(),

				Reason: "handle must be ASCII letters, digits, '.', '-', '_' or ':'",
			});
		}

		let mut Guard = self.Lock();

		let State = &mut *Guard;

		match State.Entries.get(&Key) {
			Some(Existing) if &Existing.Owner == Owner => {},

			Some(Existing) => {
				return Err(Rejection::Not_Owner {
					Family: Family.to_string(),

					ID: ID.to_string(),

					Existing_Owner: Existing.Owner.As_Str().to_string(),

					Attempting_Owner: Owner.As_Str().to_string(),
				});
			},

			None => {
				return Err(Rejection::Unknown {
					Family: Family.to_string(),

					ID: ID.to_string(),
				});
			},
		}

		if let Some(Existing_Key) = State.Dom.get(Handle) {
			if Existing_Key != &Key {
				return Err(Rejection::Dom_Conflict {
					Handle: Handle.to_string(),

					Existing_Family: Existing_Key.Family.clone(),

					Existing_ID: Existing_Key.ID.clone(),

					Attempting_Family: Family.to_string(),

					Attempting_ID: ID.to_string(),
				});
			}
		}

		let Previous = State
			.Entries
			.get(&Key)
			.and_then(|Existing| Existing.Dom_Handle.clone());

		if let Some(Previous) = Previous {
			if Previous != Handle {
				State.Dom.remove(&Previous);
			}
		}

		State.Dom.insert(Handle.to_string(), Key.clone());

		if let Some(Existing) = State.Entries.get_mut(&Key) {
			Existing.Dom_Handle = Some(Handle.to_string());
		}

		Ok(())
	}

	/// Removes the DOM handle associated with a registered object.
	///
	/// # Errors
	///
	/// Returns `Rejection::Unknown` or `Rejection::Not_Owner`.
	pub fn Detach_Dom(
		&self,

		Family: &str,

		ID: &str,

		Owner: &Owner,
	) -> Result<Option<String>, Rejection> {
		let Key = Self::Valid_Key(Family, ID)?;

		Self::Valid_Owner(Owner)?;

		let mut Guard = self.Lock();

		let State = &mut *Guard;

		match State.Entries.get(&Key) {
			Some(Existing) if &Existing.Owner == Owner => {},

			Some(Existing) => {
				return Err(Rejection::Not_Owner {
					Family: Family.to_string(),

					ID: ID.to_string(),

					Existing_Owner: Existing.Owner.As_Str().to_string(),

					Attempting_Owner: Owner.As_Str().to_string(),
				});
			},

			None => {
				return Err(Rejection::Unknown {
					Family: Family.to_string(),

					ID: ID.to_string(),
				});
			},
		}

		let Removed = State
			.Entries
			.get_mut(&Key)
			.and_then(|Existing| Existing.Dom_Handle.take());

		if let Some(Handle) = &Removed {
			State.Dom.remove(Handle);
		}

		Ok(Removed)
	}

	/// Returns the registered object under the key, if any.
	pub fn Get(&self, Family: &str, ID: &str) -> Option<Entry<Value>>
	where
		Value: Clone, {
		let Key = Key::New(Family, ID);

		self.Lock().Entries.get(&Key).cloned()
	}

	/// Reports whether an object is registered under the key.
	pub fn Contains(&self, Family: &str, ID: &str) -> bool {
		self.Lock().Entries.contains_key(&Key::New(Family, ID))
	}

	/// Returns the owner of the object under the key, if any.
	pub fn Owner_Of(&self, Family: &str, ID: &str) -> Option<Owner> {
		self.Lock()
			.Entries
			.get(&Key::New(Family, ID))
			.map(|Entry| Entry.Owner.clone())
	}

	/// Returns the DOM handle associated with the object, if any.
	pub fn Dom_Handle_Of(&self, Family: &str, ID: &str) -> Option<String> {
		self.Lock()
			.Entries
			.get(&Key::New(Family, ID))
			.and_then(|Entry| Entry.Dom_Handle.clone())
	}

	/// Returns every registered object in ascending key order.
	pub fn Entries(&self) -> Vec<Entry<Value>>
	where
		Value: Clone, {
		self.Lock().Entries.values().cloned().collect()
	}

	/// Returns the number of registered objects.
	pub fn Len(&self) -> usize { self.Lock().Entries.len() }

	/// Reports whether the ledger holds no objects.
	pub fn Is_Empty(&self) -> bool { self.Lock().Entries.is_empty() }

	/// Returns how many objects `Owner` currently owns.
	pub fn Count_For_Owner(&self, Owner: &Owner) -> usize {
		self.Lock()
			.Entries
			.values()
			.filter(|Entry| &Entry.Owner == Owner)
			.count()
	}

	/// Returns how many objects the family currently owns.
	pub fn Count_For_Family(&self, Family: &str) -> usize {
		self.Lock().Entries.keys().filter(|Key| Key.Family == Family).count()
	}

	/// Returns the last issued registration instance sequence.
	pub fn Sequence(&self) -> u64 { self.Lock().Next_Sequence }

	/// Removes an object without an owner check; used by an owning state on
	/// teardown. Returns the removed entry, if any.
	pub fn Release(&self, Family: &str, ID: &str) -> Option<Entry<Value>> {
		let mut Guard = self.Lock();

		let State = &mut *Guard;

		let Key = Key::New(Family, ID);

		let Removed = State.Entries.remove(&Key)?;

		if let Some(Handle) = &Removed.Dom_Handle {
			State.Dom.remove(Handle);
		}

		State.Counters.Disposals += 1;

		Some(Removed)
	}

	/// Returns a copy of the lifetime counters.
	pub fn Counters(&self) -> Counters { self.Lock().Counters }

	/// Compares observed DOM handles with the registered associations.
	///
	/// `Observed` is the caller's observed DOM handle list; the result lists
	/// orphans (observed but unowned), missing (registered but not observed)
	/// and duplicate observed handles, all sorted and unique.
	pub fn Audit_Dom(&self, Observed: &[String]) -> Dom_Audit {
		let mut Guard = self.Lock();

		let State = &mut *Guard;

		let Registered: BBTreeSet<String> = State.Dom.keys().cloned().collect();

		let mut Seen: BBTreeMap<String, usize> = BBTreeMap::new();

		for Handle in Observed {
			*Seen.entry(Handle.clone()).or_insert(0) += 1;
		}

		let Orphans: Vec<String> = Seen
			.keys()
			.filter(|Handle| !Registered.contains(*Handle))
			.cloned()
			.collect();

		let Missing: Vec<String> = Registered
			.iter()
			.filter(|Handle| !Seen.contains_key(*Handle))
			.cloned()
			.collect();

		let Duplicates: Vec<String> = Seen
			.iter()
			.filter(|(_, Count)| **Count > 1)
			.map(|(Handle, _)| Handle.clone())
			.collect();

		State.Counters.Orphans_Detected += Orphans.len() as u64;

		Dom_Audit { Orphans, Missing, Duplicates }
	}
}

impl<Value> Default for Registry<Value> {
	fn default() -> Self { Self::New() }
}
