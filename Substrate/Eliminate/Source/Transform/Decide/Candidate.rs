//! # Eliminate::Transform::Decide::Candidate: a binding worth considering
//!
//! ## Contract
//!
//! - `DecideCandidate`: one value binding (`let` or block `const`) that passed
//!   the structural filter: its `Identifier` name, the `StmtIndex` of its
//!   statement in the block, a cloned `Initializer` and an optional `Type`
//!   annotation.
//! - `MUST` hold a plain identifier name (optionally wrapped in a `Pat::Type`
//!   annotation), an index inside the block and an owned clone of the
//!   initialiser (mechanism: `Collect::Fn` builds the value only for a
//!   `Pat::Ident`, or a `Pat::Type` around one, with an initialiser).
//!
//! ## Limits
//!
//! - Carries no `mut`, `ref` or `@` subpattern qualifier; the structural filter
//!   refuses those bindings.
//! - Carries no span or reference into the block; the statement index is the
//!   only link back.
//!
//! Because: the initialiser is cloned so a reader can hold it while the
//! statement list is mutated, and the index locates the statement to remove.

/// A `let` binding that may be inlinable.
#[derive(Debug, Clone)]
pub struct DecideCandidate {
	/// The identifier name, e.g. `URI`.
	pub Identifier: String,

	/// Index of this `Stmt::Local` within the block's statements.
	pub StmtIndex: usize,

	/// A clone of the initialiser expression.
	pub Initializer: syn::Expr,

	/// The type annotation the binding carried, if any; the inliner emits it
	/// around the replacement so generic inference still resolves.
	pub Type: Option<syn::Type>,
}
