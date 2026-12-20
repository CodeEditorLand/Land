//! # Query::Artefact: the published artefacts, as tracked queries
//!
//! ## Contract
//!
//! - `All` MUST sort captured artefacts by `(Element, Kind)` once; the
//!   by-element-and-kind query MUST answer from the same capture.
//! - A second order or a re-shaped key MUST be refused: the row is
//!   `Publish::Published`.
//!
//! ## Limits
//!
//! - The capture is the input; answers are memoised against it.
//! - No sorting per caller.

use crate::Publish::Published;

/// Every artefact, in key order.
#[salsa::tracked]
pub fn All(
	Database:&dyn super::Database::DB,

	Input:super::Table::Struct,
) -> Vec<Published> {

	let mut Row = Input.Artefacts(Database).clone();

	Row.sort_by(|A, B| (&A.Element, &A.Kind).cmp(&(&B.Element, &B.Kind)));

	Row
}

/// One artefact by element and kind.
#[salsa::tracked]
pub fn One(
	Database:&dyn super::Database::DB,

	Input:super::Table::Struct,

	Element:String,

	Kind:String,
) -> Option<Published> {

	All(Database, Input)
		.iter()
		.find(|Each| Each.Element == Element && Each.Kind == Kind)
		.cloned()
}
