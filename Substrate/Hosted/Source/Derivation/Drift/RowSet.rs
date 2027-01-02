//! # Hosted::Derivation::Drift::RowSet: declared redb row-set shape and row verification
//!
//! ## Contract
//!
//! - `Struct`: one declared redb row set: `Table`, expected fresh rows
//!   (`Expected`) and store rows (`Actual`), each `Key -> canonical row text`.
//! - `New`, `With_Expected` and `With_Actual` build one row set; `Digest`
//!   is the sorted `Key NUL value-digest LF` digest of one row map, and
//!   `Expected_Digest` / `Actual_Digest` digest the declared maps.
//! - `Verify_Rows::Fn(Rows, Regen)`: compare declared row sets against store
//!   rows in parallel and report `MissingRows`, `StaleRows` and `ExtraRows`
//!   findings sorted and deduplicated.
//!
//! ## Limits
//!
//! - Pure comparison; reading `Target/Knowledge.redb` stays with
//!   `Store::Derived::Read` in the caller.

/// One declared redb row set: row key -> canonical row text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Struct {
	/// Logical table or row-set name (for example `DerivedFeatureGraph` or
	/// `DerivedKnowledgeDCEPlan`).
	pub Table: String,

	/// Fresh rows produced by the derivation.
	pub Expected: BBTreeMap<String, String>,

	/// Rows currently stored in `Target/Knowledge.redb`.
	pub Actual: BBTreeMap<String, String>,
}

pub mod Actual_Digest;

pub mod Digest;

pub mod Expected_Digest;

pub mod New;

pub mod Verify_Row_Set;

pub mod Verify_Rows;

pub mod With_Actual;

pub mod With_Expected;

use bbtree::unsync::BBTreeMap;
