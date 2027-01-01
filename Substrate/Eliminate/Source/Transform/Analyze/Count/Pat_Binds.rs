//! # Eliminate::Transform::Analyze::Count::Pat_Binds: whether a pattern binds a name
//!
//! ## Contract
//!
//! - `Fn(Pattern:&Pat, Target:&str) -> bool`: whether `Pattern` binds `Target`
//!   anywhere in the pattern tree: a plain, `mut`, `ref`, typed or `@`
//!   identifier, or an identifier nested in a tuple, slice, struct, tuple
//!   struct, reference, or-pattern or parenthesised pattern.
//! - `In_Expr(E:&Expr, Target:&str) -> bool`: whether `E` contains a `let
//!   <Pattern>` condition whose pattern binds `Target` (an `if let` / `while
//!   let` condition, including a `let` chain).
//!
//! ## Limits
//!
//! - Patterns only; a path that names a constant is not a binding.
//! - Does not decide scope extent; callers skip the guarded branch or body.

/// Whether a pattern binds `Target` anywhere in its tree.
pub fn Fn(Pattern: &Pat, Target: &str) -> bool {
	let mut Finder = Finder { Target, Found: false };

	Finder.visit_pat(Pattern);

	Finder.Found
}

/// Whether an expression contains a `let` condition whose pattern binds
/// `Target`.
pub fn In_Expr(E: &Expr, Target: &str) -> bool {
	let mut Finder = Finder { Target, Found: false };

	Finder.visit_expr(E);

	Finder.Found
}

/// The pattern walk: records the first binding identifier equal to `Target`.
struct Finder<'a> {
	Target: &'a str,

	Found: bool,
}

impl<'a, 'ast> Visit<'ast> for Finder<'a> {
	fn visit_pat_ident(&mut self, Node: &'ast syn::PatIdent) {
		match self.Found {
			true => return,

			false => {},
		}

		match Node.ident == self.Target {
			true => self.Found = true,

			false => visit::visit_pat_ident(self, Node),
		}
	}

	fn visit_expr_let(&mut self, Node: &'ast syn::ExprLet) {
		match self.Found {
			true => return,

			false => {},
		}

		match Fn(&Node.pat, self.Target) {
			true => self.Found = true,

			false => visit::visit_expr_let(self, Node),
		}
	}
}

use syn::{
	Expr,
	Pat,
	visit::{self, Visit},
};
