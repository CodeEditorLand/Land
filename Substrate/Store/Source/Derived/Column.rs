//! # LibraryStore::Derived::Column: one named, typed value of a derived row
//!
//! ## Contract
//!
//! - `Name` MUST be non-empty and unique within its row; `Value` carries the
//!   typed column value.
//!
//! ## Limits
//!
//! - No null values; omit the column instead.

/// One named, typed value of a derived row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type {

	/// The column name, unique within its row.
	pub Name:String,

	/// The typed column value.
	pub Value:Value::Enum,
}

use super::Value;
