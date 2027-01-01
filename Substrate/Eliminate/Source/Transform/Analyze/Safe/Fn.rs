//! # Eliminate::Transform::Analyze::Safe::Fn: the size and unsafe ceiling

/// Whether the initialiser is small enough and free of `unsafe`.
pub fn Fn(E: &Expr, MaxSize: usize) -> bool {
	NodeCount::Fn(E) <= MaxSize && !ContainsUnsafe::Fn(E)
}

use syn::Expr;

use super::Support::Measure::{ContainsUnsafe, NodeCount};
