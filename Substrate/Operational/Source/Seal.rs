//! # Operational::Seal: the shared validation and sealing helpers
//!
//! ## Contract
//!
//! - `Digest(<Parts>) -> <Digest>`: join `<Parts>` with `|` and hash through
//!   `Kernel::Identity::Digest`; `Digest_Rows` delegates to
//!   `Kernel::Identity::Digest_Rows`.
//! - `Require`, `One_Of` and `Sealed` MUST delegate to `Kernel::Identity` and
//!   refuse with the named subject/id/field.
//!
//! ## Limits
//!
//! - Pure validation/sealing only; no store reads.
//! - `Known` row lookup stays in `Store::Seal`.

pub fn Digest(Parts:&[&str]) -> String { ::Kernel::Identity::Digest(Parts) }

pub fn Digest_Rows(Rows:Vec<(String, Vec<u8>)>) -> String {
	::Kernel::Identity::Digest_Rows(Rows)
}

pub fn Require(Subject:&str, Values:&[(&str, &str)]) -> Result<(), String> {
	::Kernel::Identity::Require(Subject, Values)
}

pub fn One_Of(
	Subject:&str,

	Id:&str,

	Field:&str,

	Value:&str,

	Allowed:&[&str],
) -> Result<(), String> {
	::Kernel::Identity::One_Of(Subject, Id, Field, Value, Allowed)
}

pub fn Sealed(
	Subject:&str,

	Id:&str,

	Stored:&str,

	Computed:&str,
) -> Result<(), String> {
	::Kernel::Identity::Sealed(Subject, Id, Stored, Computed)
}
