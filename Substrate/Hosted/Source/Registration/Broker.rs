//! # Hosted::Registration::Broker: the one typed registration table

/// Thread-safe registration table keyed by `(Family, Key)`.
#[derive(Debug)]
pub struct Broker {
	/// Entries and generation under one lock.
	State:Mutex<State>,
}

/// Entries and generation protected by the broker lock.
#[derive(Debug)]
struct State {
	/// Registrations in ascending `(Family, Key)` order.
	Entries:BTreeMap<(String, Key), Entry>,

	/// Monotonic generation; advanced on every accepted write and `Clear`.
	Generation:u64,
}

impl Broker {
	/// Creates an empty broker at generation `0`.
	pub const fn New() -> Self {
		Self {
			State:Mutex::new(State {
				Entries:BTreeMap::new(),

				Generation:0,
			}),
		}
	}

	/// Locks the broker, recovering a poisoned guard.
	fn Lock(&self) -> MutexGuard<'_, State> {
		self.State.lock().unwrap_or_else(crate::Poison::Recover::Fn)
	}

	/// Validates the family, key and owner before a write.
	fn Validate(
		Family:&str,

		Key:&Key,

		Owner:&str,
	) -> Result<(), Refusal> {
		if Family.trim().is_empty() {
			return Err(Refusal::Invalid(
				Family,
				&Key.As_Str(),
				"family must not be empty",
			));
		}

		if Owner.trim().is_empty() {
			return Err(Refusal::Invalid(
				Family,
				&Key.As_Str(),
				"owner must not be empty",
			));
		}

		if !Key.Is_Valid() {
			return Err(Refusal::Invalid(
				Family,
				&Key.As_Str(),
				"key text must not be empty",
			));
		}

		Ok(())
	}

	/// Registers a new key; any existing key is refused with `Duplicate`.
	pub fn Register(
		&self,

		Family:&str,

		Key:Key,

		Owner:&str,
	) -> Result<Outcome, Refusal> {
		Self::Validate(Family, &Key, Owner)?;

		let mut Guard = self.Lock();

		let Slot = (Family.to_string(), Key.clone());

		if let Some(Existing) = Guard.Entries.get(&Slot) {
			return Err(Refusal::Duplicate(
				Family,
				&Key,
				&Existing.Owner,
				Owner,
			));
		}

		Guard.Generation = Guard.Generation.wrapping_add(1);

		let Registration = Entry {
			Family:Family.to_string(),

			Key:Key.clone(),

			Owner:Owner.to_string(),

			Generation:Guard.Generation,
		};

		Guard.Entries.insert(Slot, Registration.clone());

		Ok(Outcome { Entry:Registration, Created:true })
	}

	/// Replaces a registration owned by the same owner, or inserts a new one;
	/// a key owned by another owner is refused with `Duplicate`.
	pub fn Replace(
		&self,

		Family:&str,

		Key:Key,

		Owner:&str,
	) -> Result<Outcome, Refusal> {
		Self::Validate(Family, &Key, Owner)?;

		let mut Guard = self.Lock();

		let Slot = (Family.to_string(), Key.clone());

		if let Some(Existing) = Guard.Entries.get(&Slot) {
			if Existing.Owner != Owner {
				return Err(Refusal::Duplicate(
					Family,
					&Key,
					&Existing.Owner,
					Owner,
				));
			}
		}

		Guard.Generation = Guard.Generation.wrapping_add(1);

		let Created = !Guard.Entries.contains_key(&Slot);

		let Registration = Entry {
			Family:Family.to_string(),

			Key:Key.clone(),

			Owner:Owner.to_string(),

			Generation:Guard.Generation,
		};

		Guard.Entries.insert(Slot, Registration.clone());

		Ok(Outcome { Entry:Registration, Created })
	}

	/// Removes a key without an owner check; used by the owning state on
	/// teardown.
	pub fn Release(&self, Family:&str, Key:&Key) -> Option<Entry> {
		let mut Guard = self.Lock();

		let Removed = Guard.Entries.remove(&(Family.to_string(), Key.clone()));

		if Removed.is_some() {
			Guard.Generation = Guard.Generation.wrapping_add(1);
		}

		Removed
	}

	/// Removes a key when `Owner` holds it; `Unknown` when absent and
	/// `Not_Owner` when another owner holds it.
	pub fn Unregister(
		&self,

		Family:&str,

		Key:&Key,

		Owner:&str,
	) -> Result<Entry, Refusal> {
		let mut Guard = self.Lock();

		let Slot = (Family.to_string(), Key.clone());

		let Some(Existing) = Guard.Entries.get(&Slot) else {
			return Err(Refusal::Unknown(Family, Key));
		};

		if Existing.Owner != Owner {
			return Err(Refusal::Not_Owner(
				Family,
				Key,
				&Existing.Owner,
				Owner,
			));
		}

		match Guard.Entries.remove(&Slot) {
			Some(Removed) => {
				Guard.Generation = Guard.Generation.wrapping_add(1);

				Ok(Removed)
			},

			None => Err(Refusal::Unknown(Family, Key)),
		}
	}

	/// Returns the registration under `(Family, Key)`.
	pub fn Get(&self, Family:&str, Key:&Key) -> Option<Entry> {
		self.Lock()
			.Entries
			.get(&(Family.to_string(), Key.clone()))
			.cloned()
	}

	/// Returns the owner of `(Family, Key)`.
	pub fn Owner(&self, Family:&str, Key:&Key) -> Option<String> {
		self.Lock()
			.Entries
			.get(&(Family.to_string(), Key.clone()))
			.map(|Entry| Entry.Owner.clone())
	}

	/// Reports whether `(Family, Key)` is registered.
	pub fn Contains(&self, Family:&str, Key:&Key) -> bool {
		self.Lock()
			.Entries
			.contains_key(&(Family.to_string(), Key.clone()))
	}

	/// Returns every registration of `Family` in ascending key order.
	pub fn Entries(&self, Family:&str) -> Vec<Entry> {
		self.Lock()
			.Entries
			.iter()
			.filter(|((Entry_Family, _), _)| Entry_Family.as_str() == Family)
			.map(|(_, Entry)| Entry.clone())
			.collect()
	}

	/// Number of registrations across every family.
	pub fn Len(&self) -> usize { self.Lock().Entries.len() }

	/// Whether the broker holds no registrations.
	pub fn Is_Empty(&self) -> bool { self.Lock().Entries.is_empty() }

	/// Removes every registration and advances the generation.
	pub fn Clear(&self) -> usize {
		let mut Guard = self.Lock();

		let Count = Guard.Entries.len();

		Guard.Entries.clear();

		Guard.Generation = Guard.Generation.wrapping_add(1);

		Count
	}

	/// Current generation.
	pub fn Generation(&self) -> u64 { self.Lock().Generation }
}

impl Default for Broker {
	fn default() -> Self { Self::New() }
}

use std::{
	collections::BTreeMap,
	sync::{Mutex, MutexGuard},
};

use super::{
	Entry::Entry,
	Key::Key,
	Outcome::Outcome,
	Refusal::Refusal,
};
