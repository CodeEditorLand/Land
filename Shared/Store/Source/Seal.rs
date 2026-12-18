//! # Store::Seal: the shared validation and sealing helpers
//!
//! ## Contract
//!
//! - `Digest(<Parts>) -> <Digest>`: join `<Parts>` with `|` and hash through
//!   `Kernel::Identity::Digest`.
//! - `Require(<Subject>, <Values>)`: MUST refuse `<Subject> needs a <Field>`
//!   when any `<Field>` value is empty.
//! - `One_Of(<Subject>, <Id>, <Field>, <Value>, <Allowed>)`: MUST refuse ``
//!   `<Subject>` `<Id>` has unknown `<Field>` `<Value>` `` when `<Value>` is
//!   not in `<Allowed>`.
//! - `Sealed(<Subject>, <Id>, <Stored>, <Computed>)`: MUST refuse ``
//!   `<Subject>` `<Id>` digest `<Stored>` != computed `<Computed>` `` when
//!   `<Stored> != <Computed>`.
//! - `Known(<Store>, <Table>, <Id>) -> bool`: whether the row exists; an absent
//!   store answers `false`.
//!
//! ## Limits
//!
//! - Identity helpers delegate to `Kernel::Identity`; `Known` is Store-specific
//!   and reads the store.
//! - `Known` turns a read error into `false`; the caller MUST name the row in
//!   its refusal.

/// Join the parts with `|` and hash them: the family digest convention.
pub fn Digest(Parts:&[&str]) -> String { ::Kernel::Identity::Digest(Parts) }

/// Require every named field to be non-empty:
/// `<Subject> needs a <Field>`.
pub fn Require(Subject:&str, Values:&[(&str, &str)]) -> Result<(), String> {
	::Kernel::Identity::Require(Subject, Values)
}

/// Require a value to be one of the allowed names:
/// `` `<Subject>` `<Id>` has unknown `<Field>` `<Value>` ``.
pub fn One_Of(
	Subject:&str,

	Id:&str,

	Field:&str,

	Value:&str,

	Allowed:&[&str],
) -> Result<(), String> {
	::Kernel::Identity::One_Of(Subject, Id, Field, Value, Allowed)
}

/// Verify a self-sealing row: the stored digest equals the computed one.
pub fn Sealed(
	Subject:&str,

	Id:&str,

	Stored:&str,

	Computed:&str,
) -> Result<(), String> {
	::Kernel::Identity::Sealed(Subject, Id, Stored, Computed)
}

/// Whether a row exists in a table by key; an absent store answers `false`
/// (the caller turns that into a refusal naming the row).
pub fn Known(
	Store:&std::path::Path,

	Table:redb::TableDefinition<'static, &'static str, &'static [u8]>,

	Id:&str,
) -> bool {
	crate::Family::Has_Row(Store, Table, Id).unwrap_or(false)
}
