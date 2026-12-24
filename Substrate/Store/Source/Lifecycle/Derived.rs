//! # LibraryStore::Lifecycle::Derived: derived values evaluated with provenance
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

pub mod Rows_Digest;

pub mod Families;

pub mod Eval;

/// One derived value: the text, its input tables with digests, and the reducer.
pub struct Value {
	pub Text:String,

	pub Inputs:Vec<(String, String)>,

	pub Digest:String,

	pub By:String,
}

