//! # Tabular::Query::Filter::Allows: typed predicate evaluation over canonical Container rows
//!
//! ## Contract
//!
//! - `Fn(<Expr>, <Row>) -> bool` MUST parse the boundary expression into a
//!   typed `Predicate::Type` and evaluate it against the canonical
//!   `Carrier::TypeDescriptor` Container row; a malformed term MUST return
//!   `false`.
//! - `Typed(<Predicate>, <Row>) -> bool` MUST evaluate an already-typed
//!   conjunction; a missing slot, field or facet MUST fail the term.
//!
//! ## Limits
//!
//! - Pure predicate evaluation over canonical Container rows; no JSON values
//!   and no store reads.

/// Whether a canonical Container row passes a boundary predicate expression.
pub fn Fn(Expr: &str, Row: &Carrier::TypeDescriptor) -> bool {
	match Predicate::Type::Parse(Expr) {
		Some(Typed) => Typed.Allows(Row),

		None => false,
	}
}

/// Whether a canonical Container row satisfies an already-typed predicate.
pub fn Typed(
	Predicate: &Predicate::Type,

	Row: &Carrier::TypeDescriptor,
) -> bool {
	Predicate.Allows(Row)
}

use crate::Query::Filter::Predicate;
