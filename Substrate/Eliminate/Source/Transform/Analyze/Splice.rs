//! # Eliminate::Transform::Analyze::Splice: whether one read may receive this initialiser
//!
//! ## Contract
//!
//! - `Fn(Initializer:&Expr, Use:&Stmt, Found:&Find::LocateFind, Typed:bool) ->
//!   bool`: whether the initialiser may be spliced at the read `Found` located
//!   in `Use`; `Typed` is true when the binding carried a type annotation.
//! - `MUST` allow only a literal or a bare path inside a macro token stream
//!   unless the macro is an expression macro (`MacroAllowed::Fn`) and the read
//!   is evaluated first (mechanism: `Found.Macro` match, `First::Fn`).
//! - `MUST` refuse an impure initialiser unless the read is evaluated before
//!   any effectful expression in `Use` (mechanism: `First::Fn`).
//! - `MUST` refuse an impure initialiser when `Use` awaits a future whose base
//!   does not contain the read: the initialiser's temporaries would live across
//!   the await point (mechanism: `AwaitingOutside::Fn`).
//! - `MUST` refuse an impure initialiser that is a branch, block or method
//!   chain whose own temporary (a guard, a buffer) is dropped at the end of the
//!   declaration statement when `Use` contains an `await`: the temporary would
//!   be held across the await point (mechanism: `Temporary::Fn`,
//!   `ContainsAwait::Fn`).
//! - `MUST` refuse an impure initialiser in a borrowing position when the
//!   statement's value can carry the borrow out of the statement (mechanism:
//!   `Found.Borrow` and `Escapes::Fn`).
//! - `MUST` refuse an initialiser whose free variables also appear in an
//!   expression evaluated before the read: the spliced text would read or move
//!   the value next to an earlier use of it; a mention after the read is
//!   harmless (mechanism: `Live::CollidesBefore::Fn`).
//! - `Effectless::Fn(Stmts) -> bool`: whether the statements contain no
//!   effectful expression, so an impure initialiser may move past them.
//! - `MUST` refuse a typed binding inside a macro token stream or as a format
//!   capture: a typed block is a `{ let ... }` the macro grammar may read as an
//!   object literal (mechanism: `Typed && (Found.Literal || Found.Macro)`).
//!   Found.Literal`).
//!
//! ## Limits
//!
//! - Reads the statement's syntax only; a collision between two distinct values
//!   that share a spelling in different scopes is refused conservatively.
//! - Treats a call to an allowlisted method (`PureMethod::Fn`) as effect-free;
//!   a user impl that logs inside `clone` or `to_string` is not seen.
//! - Does not type-check, so a borrow conflict that shares no identifier
//!   (`self.field` vs `self`) is not seen; an escaping tail is allowed only
//!   when its outer call is in `OwnedMethod::Fn` (owned result, not a borrow).
//!
//! Because: the AST rewriter and the byte-preserving splice must accept the
//! same reads, so the decision is one predicate over `Find`'s answer.

/// Whether the initialiser may be spliced at the read.
pub fn Fn(
	Initializer:&Expr,

	Use:&Stmt,

	Found:&Find::LocateFind,

	Typed:bool,
) -> bool {

	match Typed && (Found.Literal || Found.Macro) {
		true => return false,

		false => {},
	}

	let First = Support::Effect::First::Fn(Use, Found.Span);

	match Found.Macro {
		true => {
			match matches!(Initializer, Expr::Lit(_) | Expr::Path(_)) {
				true => {},

				false => {
					match Found
						.MacroPath
						.as_deref()
						.map(Support::Effect::MacroAllowed::Fn)
						.unwrap_or(false)

						&& First
						&& !Found.MacroPrefix
					{
						true => {},

						false => return false,
					}
				},
			}
		},

		false => {
			match Safe::Pure::Fn(Initializer) {
				true => {},

				false => {
					match First {
						true => {},

						false => return false,
					}

					match Found.Borrow && Support::Value::Escapes::Fn(Use) {
						true => return false,

						false => {},
					}
				},
			}
		},
	}

	match !Safe::Pure::Fn(Initializer)

		&& Support::Await::Awaiting::Fn(Initializer, Use, Found.Span)

	{
		true => return false,

		false => {},
	}

	match Live::CollidesBefore::Fn(Initializer, Use, Found.Span) {
		true => return false,

		false => {},
	}

	true
}

mod Support;

pub(in crate::Transform::Analyze) mod BorrowMethod;

pub mod Effectless;

pub(in crate::Transform::Analyze) mod PureMethod;

use syn::{Expr, Stmt};

use crate::Transform::Locate::Find;

use super::{Live, Safe};
