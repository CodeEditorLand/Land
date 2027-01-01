//! # Syntactic::Summary::Item: one declared source item Container row
//!
//! ## Contract
//!
//! - One declared source item is the canonical
//!   `Carrier::Container<SummaryItemKind>` row; its typed fields live in `Body`
//!   and its identity is `NoticeID`.
//! - An item without a stated kind MUST be refused (`Validate_Item`).
//!
//! ## Limits
//!
//! - Data row only; parsing stays with the Rust and TypeScript readers.

/// Typed body of one declared source item Container row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Body {
	/// `mod`, `struct`, `enum`, `trait`, `fn`, `impl`, `macro`, `class`,
	/// `const`.
	pub Kind: String,

	/// The declared name, or empty when the construct is anonymous (an
	/// `impl`).
	pub Name: String,
}

/// Validates one declared source item row body.
pub fn Validate_Item(Body: &Body) -> Result<(), String> {
	if Body.Kind.trim().is_empty() {
		return Err(String::from("summary item: kind must be stated"));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	SummaryItemKind,
	"SummaryItem",
	Body,
	Validate_Item
);

/// Canonical declared source item Container row alias.
pub type SummaryItemRow = ::Carrier::Container<SummaryItemKind>;

/// Builds one declared source item Container row with its canonical identity.
pub fn New(Kind: String, Name: String) -> SummaryItemRow {
	SummaryItemKind::Row_Of(
		format!("summary-item:{Kind}:{Name}"),
		Body { Kind, Name },
	)
}

use ::Carrier::ContainerRow;
