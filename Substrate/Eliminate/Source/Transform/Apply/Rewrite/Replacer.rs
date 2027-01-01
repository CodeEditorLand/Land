//! # Eliminate::Transform::Apply::Rewrite::Replacer: replace the const's single read

/// The visitor that replaces the const's single read with its typed block.
pub(super) struct RewriteReplacer {
	/// The const's name.
	pub(super) Name: String,

	/// The typed block that replaces the read.
	pub(super) Replacement: Expr,

	/// True once the read has been replaced.
	pub(super) Done: bool,
}

mod VisitMut;

use syn::Expr;
