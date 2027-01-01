//! # Hosted::Registration::Broker: typed provider registration over the one ownership ledger
//!
//! ## Contract
//!
//! - `Broker`: a thin typed adapter over
//!   `Hosted::Object::Registry::Registry<u64>`; there is no second registration
//!   table. The object registry owns every entry, owner, sequence and refusal
//!   counter; `Broker` owns only the provider-registration key encoding
//!   (`handle:<n>`, `identifier:<text>`, `selector:<text>` encoded as hex in
//!   the object id) and the write-generation counter preserved for the provider
//!   adapter.
//! - `Register` refuses any existing key with `Duplicate` (including the same
//!   owner); `Replace` updates an existing key only for the same owner and
//!   refuses a different owner with `Duplicate`; `Unregister` is the
//!   owner-checked removal (`Unknown` when absent, `Not_Owner` when another
//!   owner holds the key); `Release` removes a key for the owning state
//!   teardown without an owner check. `Get`, `Owner`, `Contains`, `Entries`,
//!   `Len`, `Is_Empty`, `Clear` and `Generation` read or reset the ledger.
//! - `MUST` keep `Family` a valid `Common::ObjectOwnership` family slug and
//!   delegate every write to `Hosted::Object::Registry`; the family table that
//!   declares each product family's key kind is
//!   `Common::Provider::Registration`.
//! - Every operation recovers a poisoned lock through `Hosted::Poison::Recover`
//!   inside `Hosted::Object::Registry` and never panics on a refused
//!   registration.
//!
//! ## Limits
//!
//! - In-memory only; the ledger stores ownership identity, not the provider
//!   payload. The owning state map keeps the payload keyed by the same key.
//! - Entries leave only through `Unregister`, `Release` or `Clear`; there is no
//!   time-based expiry.
//! - `Entries` decodes and re-sorts by the provider key; the object ledger's
//!   own order is by encoded id.

/// Typed provider-registration adapter over one object ownership ledger.
#[derive(Debug)]
pub struct Broker {
	/// One shared ownership ledger instance for this broker's owning state.
	Registry: Arc<Registry<u64>>,

	/// Monotonic write generation preserved for the provider adapter.
	Generation: AtomicU64,
}

impl Broker {
	/// Creates an empty broker over a fresh ownership ledger at generation `0`.
	pub fn New() -> Self {
		Self {
			Registry: Arc::new(Registry::New()),

			Generation: AtomicU64::new(0),
		}
	}

	/// Advances and returns the next write generation.
	fn Next_Generation(&self) -> u64 {
		self.Generation.fetch_add(1, Ordering::SeqCst).wrapping_add(1)
	}

	/// Validates the family, key and owner before a write.
	fn Validate(Family: &str, Key: &Key, Owner: &str) -> Result<(), Refusal> {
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

	/// Converts one object-ledger entry into a provider registration entry.
	fn Entry_Of(Object: Object_Entry<u64>, Fallback: &Key) -> Entry {
		let Key =
			Decode_Key(&Object.Key.ID).unwrap_or_else(|| Fallback.clone());

		Entry {
			Family: Object.Key.Family,

			Key,

			Owner: Object.Owner.As_Str().to_string(),

			Generation: Object.Value,
		}
	}

	/// Maps an object-ledger refusal to the provider-registration refusal.
	fn Map_Rejection(Family: &str, Key: &Key, Cause: Rejection) -> Refusal {
		match Cause {
			Rejection::Duplicate {
				Existing_Owner, Attempting_Owner, ..
			} => {
				Refusal::Duplicate(
					Family,
					Key,
					&Existing_Owner,
					&Attempting_Owner,
				)
			},

			Rejection::Not_Owner {
				Existing_Owner, Attempting_Owner, ..
			} => {
				Refusal::Not_Owner(
					Family,
					Key,
					&Existing_Owner,
					&Attempting_Owner,
				)
			},

			Rejection::Unknown { .. } => Refusal::Unknown(Family, Key),

			Rejection::Invalid_Key { Reason, .. } => {
				Refusal::Invalid(Family, &Key.As_Str(), Reason)
			},

			Rejection::Invalid_Owner { .. } => {
				Refusal::Invalid(
					Family,
					&Key.As_Str(),
					"owner must not be empty",
				)
			},

			_ => {
				Refusal::Invalid(
					Family,
					&Key.As_Str(),
					"ownership registration refused",
				)
			},
		}
	}

	/// Registers a new key; any existing key is refused with `Duplicate`.
	pub fn Register(
		&self,

		Family: &str,

		Key: Key,

		Owner: &str,
	) -> Result<Outcome, Refusal> {
		Self::Validate(Family, &Key, Owner)?;

		let Generation = self.Next_Generation();

		let ID = Encode_Key(&Key);

		self.Registry
			.Register(Family, &ID, Object_Owner::New(Owner), Generation)
			.map_err(|Cause| Self::Map_Rejection(Family, &Key, Cause))?;

		Ok(Outcome {
			Entry: Entry {
				Family: Family.to_string(),

				Key,

				Owner: Owner.to_string(),

				Generation,
			},

			Created: true,
		})
	}

	/// Replaces a registration owned by the same owner, or inserts a new one;
	/// a key owned by another owner is refused with `Duplicate`.
	pub fn Replace(
		&self,

		Family: &str,

		Key: Key,

		Owner: &str,
	) -> Result<Outcome, Refusal> {
		Self::Validate(Family, &Key, Owner)?;

		let Generation = self.Next_Generation();

		let ID = Encode_Key(&Key);

		let Receipt = self
			.Registry
			.Upsert(Family, &ID, Object_Owner::New(Owner), Generation)
			.map_err(|Cause| Self::Map_Rejection(Family, &Key, Cause))?;

		Ok(Outcome {
			Entry: Entry {
				Family: Family.to_string(),

				Key,

				Owner: Owner.to_string(),

				Generation,
			},

			Created: Receipt.Created,
		})
	}

	/// Removes a key without an owner check; used by the owning state on
	/// teardown.
	pub fn Release(&self, Family: &str, Key: &Key) -> Option<Entry> {
		let ID = Encode_Key(Key);

		let Removed = self.Registry.Release(Family, &ID)?;

		let _ = self.Next_Generation();

		Some(Self::Entry_Of(Removed, Key))
	}

	/// Removes a key when `Owner` holds it; `Unknown` when absent and
	/// `Not_Owner` when another owner holds it.
	pub fn Unregister(
		&self,

		Family: &str,

		Key: &Key,

		Owner: &str,
	) -> Result<Entry, Refusal> {
		let ID = Encode_Key(Key);

		let Some(Existing) = self.Registry.Owner_Of(Family, &ID) else {
			return Err(Refusal::Unknown(Family, Key));
		};

		if Existing.As_Str() != Owner {
			return Err(Refusal::Not_Owner(
				Family,
				Key,
				Existing.As_Str(),
				Owner,
			));
		}

		let Removed = self
			.Registry
			.Dispose(Family, &ID, &Object_Owner::New(Owner))
			.map_err(|Cause| Self::Map_Rejection(Family, Key, Cause))?;

		let _ = self.Next_Generation();

		Ok(Self::Entry_Of(Removed, Key))
	}

	/// Returns the registration under `(Family, Key)`.
	pub fn Get(&self, Family: &str, Key: &Key) -> Option<Entry> {
		let ID = Encode_Key(Key);

		self.Registry.Get(Family, &ID).map(|Each| Self::Entry_Of(Each, Key))
	}

	/// Returns the owner of `(Family, Key)`.
	pub fn Owner(&self, Family: &str, Key: &Key) -> Option<String> {
		let ID = Encode_Key(Key);

		self.Registry
			.Owner_Of(Family, &ID)
			.map(|Each| Each.As_Str().to_string())
	}

	/// Reports whether `(Family, Key)` is registered.
	pub fn Contains(&self, Family: &str, Key: &Key) -> bool {
		self.Registry.Contains(Family, &Encode_Key(Key))
	}

	/// Returns every registration of `Family` in ascending key order.
	pub fn Entries(&self, Family: &str) -> Vec<Entry> {
		let mut Out: Vec<Entry> = self
			.Registry
			.Entries()
			.into_iter()
			.filter_map(|Each| {
				if Each.Key.Family.as_str() != Family {
					return None;
				}

				let Key = Decode_Key(&Each.Key.ID)?;

				Some(Self::Entry_Of(Each, &Key))
			})
			.collect();

		Out.sort_by(|Left, Right| Left.Key.cmp(&Right.Key));

		Out
	}

	/// Number of registrations across every family.
	pub fn Len(&self) -> usize { self.Registry.Len() }

	/// Whether the broker holds no registrations.
	pub fn Is_Empty(&self) -> bool { self.Registry.Is_Empty() }

	/// Removes every registration and advances the generation.
	pub fn Clear(&self) -> usize {
		let Count = self.Registry.Clear();

		let _ = self.Next_Generation();

		Count
	}

	/// Current generation.
	pub fn Generation(&self) -> u64 { self.Generation.load(Ordering::SeqCst) }
}

impl Default for Broker {
	fn default() -> Self { Self::New() }
}

/// Encodes one provider key as a hex object-ledger id.
fn Encode_Key(Key: &Key) -> String {
	let Text = Key.As_Str();

	let mut Out = String::with_capacity(Text.len() * 2);

	for Byte in Text.as_bytes() {
		let _ = write!(Out, "{Byte:02x}");
	}

	Out
}

/// Decodes a hex object-ledger id back into the provider key.
fn Decode_Key(ID: &str) -> Option<Key> {
	if ID.len() % 2 != 0 {
		return None;
	}

	let mut Bytes: Vec<u8> = Vec::with_capacity(ID.len() / 2);

	let mut Index = 0usize;

	while Index < ID.len() {
		let Byte = u8::from_str_radix(ID.get(Index..Index + 2)?, 16).ok()?;

		Bytes.push(Byte);

		Index += 2;
	}

	let Text = String::from_utf8(Bytes).ok()?;

	let (Kind, Rest) = Text.split_once(':')?;

	match Kind {
		"handle" => Some(Key::Handle(Rest.parse().ok()?)),

		"identifier" => Some(Key::Identifier(Rest.to_string())),

		"selector" => Some(Key::Selector(Rest.to_string())),

		_ => None,
	}
}

use std::{
	fmt::Write as _,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use crate::Object::{
	Entry::Entry as Object_Entry,
	Owner::Owner as Object_Owner,
	Registry::Registry,
	Rejection::Rejection,
};
use super::{Entry::Entry, Key::Key, Outcome::Outcome, Refusal::Refusal};
