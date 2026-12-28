//! # Projective::Render::Plan: what a projection owner declares
//!
//! ## Contract
//!
//! - `Struct` is what an owner declares; `Table::Fn` assembles the table from
//!   it.
//!
//! ## Limits
//!
//! - The owner names its columns and templates (domain knowledge stays with the
//!   owner); this module owns rendering, digesting and gating.

/// A projection plan: what an owner declares; `Table` assembles the table from
/// it.
///
/// The owner names its columns and templates (domain knowledge stays with the
/// owner); this module owns rendering, digesting and gating.
pub struct Struct<'a> {

	pub Element:&'a str,

	pub Title:&'a str,

	/// The destination the projection is rendered for (`app`, `headless`,
	/// `inspection`, `revision`), or empty when destination-neutral.
	pub Destination:&'a str,

	/// The selection (`Composition+Host`) the projection was rendered
	/// under, or empty when selection-neutral.
	pub Selection:&'a str,

	pub Columns:&'a [super::Column::Struct<'a>],
}
