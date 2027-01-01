//! # Eliminate::Transform::Analyze::Live::CollidesBefore: whether a free name appears before the read

/// Whether a free identifier of the initialiser also appears in an expression
/// evaluated before `Read`.
///
/// An inlined replacement evaluates at the read site: `g(A, X)` where the
/// initialiser reads `A` moves `A` before the read, while `g(X, A)` or a
/// `match` arm after the scrutinee reads `A` after it and is harmless. Only
/// expressions ending before the read are compared, so a later mention of the
/// same name no longer refuses the splice.
pub fn Fn(Initializer: &Expr, Use: &Stmt, Read: proc_macro2::Span) -> bool {
	let FreeVars = CollectFreeIdentifiers::Fn(Initializer);

	match FreeVars.is_empty() {
		true => return false,

		false => {},
	}

	let Start = Read.start();

	let mut Collector = BeforeIdentifiers::BeforeBeforeIdentifiers {
		Names: vec![],

		Read: (Start.line, Start.column),
	};

	Collector.visit_stmt(Use);

	FreeVars.iter().any(|Name| Collector.Names.contains(Name))
}

use syn::{Expr, Stmt, visit::Visit};

use super::{Before::BeforeIdentifiers, Collect::CollectFreeIdentifiers};
