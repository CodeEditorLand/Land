//! # Hosted::Object::Entry: one registered object and its receipt
//!
//! ## Contract
//!
//! - `Entry<Value = ()>`: one owned object: `Key`, `Owner`, the caller's
//!   payload `Value`, the optional associated `Dom_Handle` and the monotonic
//!   `Sequence` of the registration instance.
//! - `Receipt`: the answer to a successful register/update: `Key`, `Owner` and
//!   the registration instance `Sequence`; no payload is cloned into it.
//! - `Counters`: lifetime counters of one registry: `Registrations`, `Updates`,
//!   `Disposals`, `Duplicates_Refused` and `Orphans_Detected`.
//!
//! ## Limits
//!
//! - `Value` defaults to `()` for a payload-free ownership ledger; payload maps
//!   remain with their runtime registries.

use super::{Key::Key, Owner::Owner};

/// One owned object.
#[derive(Debug, Clone)]
pub struct Entry<Value = ()> {
	/// Stable object key.
	pub Key: Key,

	/// The one owner of the object.
	pub Owner: Owner,

	/// Caller payload; `()` for a payload-free ledger.
	pub Value: Value,

	/// Associated DOM handle, when the family has one.
	pub Dom_Handle: Option<String>,

	/// Monotonic registration instance sequence.
	pub Sequence: u64,
}

/// Answer to a successful register or update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
	/// Stable object key.
	pub Key: Key,

	/// The one owner of the object.
	pub Owner: Owner,

	/// Registration instance sequence.
	pub Sequence: u64,

	/// Whether this receipt created a new registration.
	pub Created: bool,
}

/// Lifetime counters of one registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counters {
	/// Successful registrations (exclusive or first upsert).
	pub Registrations: u64,

	/// Successful same-owner updates (upsert or update).
	pub Updates: u64,

	/// Successful disposals (single or owner-scope).
	pub Disposals: u64,

	/// Refused duplicate registrations (including different-owner upserts).
	pub Duplicates_Refused: u64,

	/// Orphan DOM handles reported by audits.
	pub Orphans_Detected: u64,
}
