//! # Syntactic::Summary::Type: one source-file summary Container row
//!
//! ## Contract
//!
//! - One source-file summary is the canonical `Carrier::Container<SummaryKind>`
//!   row; its typed fields live in `Body`, its identity is `NoticeID` and its
//!   provenance lives in the canonical `Origin` slot.
//! - `Item_Links` and `Import_Links` are the canonical `Link<Contains>` and
//!   `Link<References>` projections of that row; there is no parallel summary
//!   projection.
//! - A summary without a stated language MUST be refused (`Validate_Summary`).

pub mod Count;

pub mod New;

/// Typed body of one source-file summary Container row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Body {
	/// `Rust` or `TypeScript`.
	pub Language: String,

	/// Every declaration, in source order.
	pub Items: Vec<Item>,

	/// Every imported module specifier, in source order.
	pub Imports: Vec<String>,

	/// How many bytes the parser read.
	pub Bytes: usize,
}

/// Validates one source-file summary row body.
pub fn Validate_Summary(Body: &Body) -> Result<(), String> {
	if Body.Language.trim().is_empty() {
		return Err(String::from("summary: language must be stated"));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	SummaryKind,
	"Summary",
	Body,
	Validate_Summary
);

/// Canonical source-file summary Container row alias.
pub type SyntacticSummaryRow = ::Carrier::Container<SummaryKind>;

/// Canonical Contains links from one summary row to each declared item row.
pub fn Item_Links(
	Summary: &SyntacticSummaryRow,
) -> Vec<::Carrier::Link<::Carrier::Contains>> {
	Summary
		.Body
		.Items
		.iter()
		.map(|Each| {
			::Carrier::Link::New(
				Summary.NoticeID.clone(),
				Each.NoticeID.clone(),
				String::from("declares"),
			)
		})
		.collect()
}

/// Canonical References links from one summary row to each imported module.
pub fn Import_Links(
	Summary: &SyntacticSummaryRow,
) -> Vec<::Carrier::Link<::Carrier::References>> {
	Summary
		.Body
		.Imports
		.iter()
		.map(|Each| {
			::Carrier::Link::New(
				Summary.NoticeID.clone(),
				Each.clone(),
				String::from("import"),
			)
		})
		.collect()
}

use crate::Summary::Item::SummaryItemRow as Item;
