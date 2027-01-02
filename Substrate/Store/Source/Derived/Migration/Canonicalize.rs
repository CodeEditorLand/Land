//! # LibraryStore::Derived::Migration::Canonicalize: re-encode one legacy row as canonical slots
//!
//! ## Contract
//!
//! - Fn projects the row through Derived::Slot::Decode and re-encodes it through
//!   Derived::Row::From_Container as canonical slot columns while preserving
//!   every legacy Body column.
//!
//! ## Limits
//!
//! - Pure in-memory row transform; step scheduling lives in Migration::All and
//!   Migration::Transform.

/// Re-encode one legacy derived row as canonical Container slot columns.
pub fn Fn(Each: &mut Row::DerivedRowType) -> Result<(), String> {
	let Container = Each.Container();

	*Each = Row::DerivedRowType::From_Container(Each.Kind, &Container);

	Ok(())
}

use crate::Derived::Row;
