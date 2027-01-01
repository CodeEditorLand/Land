//! # Eliminate::Transform::Analyze::Splice::Support::Await::AwaitingOutside: an await whose base excludes the read

/// Whether an `await` in `Use` awaits a future whose base does not contain the
/// read: merging the binding into that statement would extend the
/// initialiser's temporaries across the await point (`MutexGuard` held over an
/// await makes the future `!Send`).
pub(in super::super::super) fn Fn(Use: &Stmt, Read: proc_macro2::Span) -> bool {
	let Start = Read.start();

	let End = Read.end();

	let mut Walker = AwaitCheck::AwaitAwaitCheck {
		Found: false,

		Read: ((Start.line, Start.column), (End.line, End.column)),
	};

	Walker.visit_stmt(Use);

	Walker.Found
}

use syn::{Stmt, visit::Visit};

use super::AwaitCheck;
