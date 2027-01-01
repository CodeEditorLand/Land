//! # LibraryStore::Foundation::Seal: the store-specific row lookup beside the pure seal helpers
//!
//! ## Contract
//!
//! - `Known(<Store>, <Table>, <ID>) -> bool`: whether the row exists; an absent
//!   store answers `false`.
//! - Pure `Digest`, `Digest_Rows`, `Require`, `One_Of` and `Sealed` live in
//!   `Operational::Seal`; callers use that path directly.
//!
//! ## Limits
//!
//! - `Known` turns a read error into `false`; the caller MUST name the row in
//!   its refusal.
//! - No second sealing implementation here.

/// Whether a row exists in a table by key; an absent store answers `false`
/// (the caller turns that into a refusal naming the row).
pub fn Known(
	Store: &std::path::Path,

	Table: redb::TableDefinition<'static, &'static str, &'static [u8]>,

	ID: &str,
) -> bool {
	crate::Foundation::Family::Has_Row::Fn(Store, Table, ID).unwrap_or(false)
}
