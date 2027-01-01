//! # Identity::Schema: the version a record is written against
//!
//! ## Contract
//!
//! - `Type::Current` is schema 2, the version a new capture writes.
//! - `Type::Fn(u32) -> Option<Type>`: returns the schema when `Value` is in
//!   `Known` (`1` or `2`), otherwise `None`.
//! - `Type::Value(&self) -> u32`: returns the schema number.
//! - `MUST` accept only the versions in `Known`; `1` is the published contract
//!   and `2` the successor.
//! - Refuses an unlisted version when constructing via `Type::Fn` (mechanism:
//!   `Option`) or deserialising (mechanism: `Deserialize` returns an error).
//!
//! ## Limits
//!
//! - Does not interpret a schema version or choose its canonical profile; the
//!   record and `Domain` consumers do.
//! - A non-integer wire value is refused by serde before `Type::Fn` runs.
//!
//! Implementation detail: `Known` is used by `Fn` and `Deserialize` alone.
//!
//! Schema index: this file holds `Schema::IdentitySchema` and declares its
//! children.

pub mod Current;

pub mod Fn;

pub mod ImplDeserialize;

pub mod ImplDisplay;

pub mod ImplSerialize;

pub mod Value;

mod Known;

/// The schema number of one identity record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IdentitySchema(u32);

// Carrier subject Kind for one identity schema row.
Carrier::Define_Container_Kind!(SchemaKind, "IdentitySchema", IdentitySchema);

/// Canonical Container row carrying one identity schema row as its Body.
pub type SchemaContainer = Carrier::Container<SchemaKind>;

/// Canonical Item-role alias for one identity schema row Container row.
pub type SchemaNotice = Carrier::Notice<SchemaKind>;

impl IdentitySchema {
	/// Wraps one identity schema row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> SchemaContainer {
		SchemaContainer::From_Body(NoticeID.into(), self.clone())
	}
}
