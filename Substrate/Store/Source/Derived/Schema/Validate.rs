//! # LibraryStore::Derived::Schema::Validate: validate one row against its kind's declaration
//!
//! ## Contract
//!
//! - `Fn(<Row>) -> Result<(), String>` MUST delegate to the declaration of
//!   `Row.Kind` and refuse an undeclared column or a wrong value shape.
//!
//! ## Limits
//!
//! - Pure validation; publish-time use lives in `Derived::Publish::Write`.

/// Validate one derived row against its kind's declared schema.
pub fn Fn(Row:&Row::Type) -> Result<(), String> {

	For::Fn(Row.Kind).Validate(Row)
}

use super::For;

use crate::Derived::Row;
