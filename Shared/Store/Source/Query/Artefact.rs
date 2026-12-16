//! # Query::Artefact: the published artefacts, as tracked queries
//!
//! ## What this is
//!
//! Two tracked functions over a capture: every artefact in key order, and one
//! artefact by element and kind.
//!
//! ## Why it exists
//!
//! `Ask` re-sorted the rows on every call. The rows are a value and the answer
//! is a function of that value, so the question belongs in the graph: the
//! capture is the input, the answers are memoised against it, and a second
//! question over the same capture does no work.
//!
//! ## What it refuses
//!
//! - A second order: `All` sorts by `(Element, Kind)` once, so every caller
//!   sees the same order without sorting again.
//! - A second key: the row is `Publish::Published`, the store's own record,
//!   never a re-shaped copy.

use crate::Publish::Published;

/// Every artefact, in key order.
#[salsa::tracked]
pub fn All(
	Database:&dyn super::Database::DB,

	Input:super::Tables::Struct,
) -> Vec<Published> {

	let mut Rows = Input.Artefacts(Database).clone();

	Rows.sort_by(|A, B| (&A.Element, &A.Kind).cmp(&(&B.Element, &B.Kind)));

	Rows
}

/// One artefact by element and kind.
#[salsa::tracked]
pub fn One(
	Database:&dyn super::Database::DB,

	Input:super::Tables::Struct,

	Element:String,

	Kind:String,
) -> Option<Published> {

	All(Database, Input)
		.iter()
		.find(|Each| Each.Element == Element && Each.Kind == Kind)
		.cloned()
}
