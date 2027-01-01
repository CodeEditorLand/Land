//! # Eliminate::Transform::Apply::Rewrite::Substitutor: the visitor that replaces one identifier

/// The visitor that replaces one identifier with one expression.
pub(super) struct RewriteSubstitutor<'a> {
	/// The identifier to replace.
	pub(super) Target: &'a str,

	/// The expression that replaces it.
	pub(super) Replacement: &'a Expr,

	/// True once the replacement has happened.
	pub(super) Substituted: bool,

	/// True when the current position is an operand position (a binary or
	/// unary operand, a receiver, a field base, an index base, a callee, a
	/// `?` base, an await base, a cast base or a reference base), which
	/// decides whether the replacement is wrapped.
	pub(super) InOperandPosition: bool,

	/// True when the current position borrows its value (a method receiver, a
	/// field or index base, a reference base or a deref): an impure
	/// replacement would be a temporary dropped before the borrow ends.
	pub(super) InBorrowPosition: bool,

	/// The type annotation the binding carried, emitted around the
	/// replacement as a typed block so inference still resolves.
	pub(super) Type: Option<&'a syn::Type>,
}

mod Substitute_Tokens;

mod VisitMut;

use syn::Expr;
