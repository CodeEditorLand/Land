//! # Eliminate::Transform::Analyze::Splice::Support::Await::Awaiting: a temporary held across an await

use syn::{Expr, Stmt};

use super::{AwaitingOutside, ContainsAwait};

use super::super::Effect::Temporary;

/// Whether inlining `Initializer` into `Use` would extend one of its own
/// temporaries across an `await`.
///
/// Two shapes do: an impure initialiser placed anywhere in a statement whose
/// awaited future's base does not contain the read, and a branch, block or
/// method chain whose inner temporary (a `MutexGuard`, a buffer) the
/// declaration statement dropped before the await - inlined into an awaited
/// statement that temporary lives to the end of the statement, across the
/// await point.
pub(in super::super::super) fn Fn(
	Initializer:&Expr,
	Use:&Stmt,
	Read:proc_macro2::Span,
) -> bool {
	match Temporary::Fn(Initializer) && ContainsAwait::Fn(Use) {
		true => return true,

		false => {},
	}

	AwaitingOutside::Fn(Use, Read)
}
