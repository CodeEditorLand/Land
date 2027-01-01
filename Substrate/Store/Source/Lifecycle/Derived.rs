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

#[path = "Derived/Rail.rs"]
pub mod Rail;

#[path = "Derived/Position.rs"]
pub mod Position;

#[path = "Derived/Manifest.rs"]
pub mod Manifest;

#[path = "Derived/Feature.rs"]
pub mod Feature;

#[path = "Derived/Rows_Digest.rs"]
pub mod Rows_Digest;

#[path = "Derived/Families.rs"]
pub mod Families;

#[path = "Derived/Eval.rs"]
pub mod Eval;

/// One derived value: the text, its input tables with digests, and the reducer.
pub struct Value {
	pub Text: String,

	pub Inputs: Vec<(String, String)>,

	pub Digest: String,

	pub By: String,
}

use std::path::Path;
