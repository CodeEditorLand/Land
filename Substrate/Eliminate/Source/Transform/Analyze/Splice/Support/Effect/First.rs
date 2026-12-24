//! # Eliminate::Transform::Analyze::Splice::Support::Effect::First: the read is evaluated before any effect

/// Whether the read is evaluated before any effectful expression in `Use`:
/// no effectful expression ends before the read begins.
pub(in super::super::super) fn Fn(Use:&Stmt, Read:proc_macro2::Span) -> bool {
	let Start = Read.start();

	let mut Walker = Before::Struct { Found:false, Read:(Start.line, Start.column) };

	Walker.visit_stmt(Use);

	!Walker.Found
}

use syn::Stmt;
use syn::spanned::Spanned;
use syn::visit::Visit;

use super::Before;
