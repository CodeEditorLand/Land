//! # LibraryStore::Derived::Schema::Validate: validate one row against its kind's declaration
//!
//! ## Contract
//!
//! - `Fn(<Row>) -> Result<(), String>` MUST delegate to the declaration of
//!   `Row.Kind` and refuse an undeclared column or a wrong value shape;
//!   `Inspect(<View>)` does the same for a borrowed decoded view.
//!
//! ## Limits
//!
//! - Pure validation; publish-time use lives in `Derived::Publish::Write`.

/// Validate one derived row against its kind's declared schema.
pub fn Fn(Row:&Row::DerivedRowType) -> Result<(), String> {

	For::Fn(Row.Kind).Validate(Row)
}

/// Validate one borrowed row view against its kind's declared schema.
pub fn Inspect(Row:&Codec::View<'_>) -> Result<(), String> {

	For::Fn(Row.Kind).Validate_View(Row)
}

use super::For;

use crate::Derived::{Codec, Row};
