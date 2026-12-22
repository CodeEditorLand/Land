//! # LibraryStore::Derived: derived values evaluated with provenance
//!
//! ## Contract
//!
//! - `Derived::Eval(Store, Family, ID)` MUST evaluate `Rail/<id>` and
//!   `Position/<family>` by their reducer and name value, input tables with
//!   digests, and producing reducer.
//! - A key with no derived evaluator MUST be refused by name; an id the reducer
//!   does not produce MUST be named absent.
//!
//! ## Limits
//!
//! - Asking a derived value names its inputs so the answer is checkable.
//! - No stored row for derived values.

use std::path::Path;

pub mod Rail;

pub mod Position;

pub mod Manifest;

pub mod Feature;

/// Digest of a table's rows read through its `Read`: the same canonical form
/// as `Family::Table_Digest` for families not registered in `Family::All()`.
fn Rows_Digest<T:serde::Serialize>(
	Rows:&[T],

	Key:impl Fn(&T) -> String,
) -> String {

	::Tabular::Row::Digest(Rows, Key).unwrap_or_default()
}

/// The derived key families `Eval` answers: `Family/ID` names one of these.
pub const Families:&[&str] = &["Rail", "Position", "Manifest", "Feature"];

/// One derived value: the text, its input tables with digests, and the reducer.
pub struct Value {

	pub Text:String,

	pub Inputs:Vec<(String, String)>,

	pub Digest:String,

	pub By:String,
}

/// Evaluate one derived key (`Rail/<id>`, `Position/<family>`).
pub fn Eval(Store:&Path, Family:&str, ID:&str) -> Result<Value, String> {

	match Family {
		"Rail" => Rail::Fn(Store, ID),

		"Position" => Position::Fn(Store, ID),

		"Manifest" => Manifest::Fn(Store, ID),

		"Feature" => Feature::Fn(Store, ID),

		_ => Err(format!("eval: `{Family}/{ID}` has no derived evaluator")),
	}
}
