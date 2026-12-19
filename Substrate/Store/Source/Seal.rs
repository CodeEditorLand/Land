//! # Store::Seal: the store-specific row lookup beside the pure seal helpers
//!
//! ## Contract
//!
//! - `Known(<Store>, <Table>, <Id>) -> bool`: whether the row exists; an absent
//!   store answers `false`.
//! - Pure `Digest`, `Digest_Rows`, `Require`, `One_Of` and `Sealed` MUST be
//!   re-exported from `Operational::Seal`.
//!
//! ## Limits
//!
//! - `Known` turns a read error into `false`; the caller MUST name the row in
//!   its refusal.
//! - No second sealing implementation here.

pub use ::Operational::Seal::{Digest, Digest_Rows, One_Of, Require, Sealed};

/// Whether a row exists in a table by key; an absent store answers `false`
/// (the caller turns that into a refusal naming the row).
pub fn Known(
	Store:&std::path::Path,

	Table:redb::TableDefinition<'static, &'static str, &'static [u8]>,

	Id:&str,
) -> bool {
	crate::Family::Has_Row(Store, Table, Id).unwrap_or(false)
}
