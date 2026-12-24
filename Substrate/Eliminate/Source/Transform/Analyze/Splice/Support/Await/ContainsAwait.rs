//! # Eliminate::Transform::Analyze::Splice::Support::Await::ContainsAwait: whether a statement awaits

/// Whether the statement contains an `await` expression anywhere.
pub(in super::super::super) fn Fn(Use:&Stmt) -> bool {
	let mut Walker = AwaitFinder::Struct { Found:false };

	Walker.visit_stmt(Use);

	Walker.Found
}

use syn::Stmt;
use syn::visit::Visit;

use super::AwaitFinder;
