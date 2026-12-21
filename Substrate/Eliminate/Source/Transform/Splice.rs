//! # Eliminate::Transform::Splice: whether one read may receive this initialiser
//!
//! ## Contract
//!
//! - `Fn(Initializer:&Expr, Use:&Stmt, Found:&Find::Struct, Typed:bool) ->
//!   bool`: whether the initialiser may be spliced at the read `Found` located
//!   in `Use`; `Typed` is true when the binding carried a type annotation.
//! - `MUST` allow only a literal or a bare path inside a macro token stream
//!   unless the macro is an expression macro (`MacroAllowed`) and the read is
//!   evaluated first (mechanism: `Found.Macro` match, `First`).
//! - `MUST` refuse an impure initialiser unless the read is evaluated before
//!   any effectful expression in `Use` (mechanism: `First`).
//! - `MUST` refuse an impure initialiser when `Use` awaits a future whose base
//!   does not contain the read: the initialiser's temporaries would live across
//!   the await point (mechanism: `AwaitingOutside`).
//! - `MUST` refuse an impure initialiser in a borrowing position when the
//!   statement's value can carry the borrow out of the statement (mechanism:
//!   `Found.Borrow` and `Escapes`).
//! - `MUST` refuse an initialiser whose free variables also appear in an
//!   expression evaluated before the read: the spliced text would read or move
//!   the value next to an earlier use of it; a mention after the read is
//!   harmless (mechanism: `Live::CollidesBefore`).
//! - `Effectless(Stmts) -> bool`: whether the statements contain no effectful
//!   expression, so an impure initialiser may move past them.
//! - `MUST` refuse a typed binding inside a macro token stream or as a format
//!   capture: a typed block is a `{ let ... }` the macro grammar may read as an
//!   object literal (mechanism: `Typed && (Found.Literal || Found.Macro)`).
//!   Found.Literal`).
//!
//! ## Limits
//!
//! - Reads the statement's syntax only; a collision between two distinct values
//!   that share a spelling in different scopes is refused conservatively.
//! - Treats a call to an allowlisted method (`PureMethod`) as effect-free; a
//!   user impl that logs inside `clone` or `to_string` is not seen.
//! - Does not type-check, so a borrow conflict that shares no identifier
//!   (`self.field` vs `self`) is not seen; an escaping tail is allowed only
//!   when its outer call is in `OwnedMethod` (owned result, not a borrow).
//!
//! Because: the AST rewriter and the byte-preserving splice must accept the
//! same reads, so the decision is one predicate over `Find`'s answer.

use syn::{
	Expr,
	Stmt,
	spanned::Spanned,
	visit::{self, Visit},
};

use super::{Find, Live, Safe};

/// Whether the initialiser may be spliced at the read.
pub fn Fn(
	Initializer:&Expr,

	Use:&Stmt,

	Found:&Find::Struct,

	Typed:bool,
) -> bool {
	match Typed && (Found.Literal || Found.Macro) {
		true => return false,

		false => {},
	}

	let First = First(Use, Found.Span);

	match Found.Macro {
		true => {
			let Plain = matches!(Initializer, Expr::Lit(_) | Expr::Path(_));

			match Plain {
				true => {},

				false => {
					let Allowed = Found
						.MacroPath
						.as_deref()
						.map(MacroAllowed)
						.unwrap_or(false);

					match Allowed && First {
						true => {},

						false => return false,
					}
				},
			}
		},

		false => {
			match Safe::Pure(Initializer) {
				true => {},

				false => {
					match First {
						true => {},

						false => return false,
					}

					match Found.Borrow && Escapes(Use) {
						true => return false,

						false => {},
					}
				},
			}
		},
	}

	match !Safe::Pure(Initializer) && AwaitingOutside(Use, Found.Span) {
		true => return false,

		false => {},
	}

	match Live::CollidesBefore(Initializer, Use, Found.Span) {
		true => return false,

		false => {},
	}

	true
}

/// Whether an `await` in `Use` awaits a future whose base does not contain the
/// read: merging the binding into that statement would extend the
/// initialiser's temporaries across the await point (`MutexGuard` held over an
/// await makes the future `!Send`).
fn AwaitingOutside(Use:&Stmt, Read:proc_macro2::Span) -> bool {
	let Start = Read.start();

	let End = Read.end();

	let mut Walker = AwaitCheck {
		Found:false,

		Read:((Start.line, Start.column), (End.line, End.column)),
	};

	Walker.visit_stmt(Use);

	Walker.Found
}

/// The visitor that notices an `await` whose base excludes the read.
struct AwaitCheck {
	/// True once such an `await` is seen.
	Found:bool,

	/// Start and end line/column of the read.
	Read:((usize, usize), (usize, usize)),
}

impl<'ast> Visit<'ast> for AwaitCheck {
	fn visit_expr_await(&mut self, Node:&'ast syn::ExprAwait) {
		match self.Found {
			true => return,

			false => {},
		}

		let Base = Node.base.span();

		let Start = Base.start();

		let End = Base.end();

		let Contains = (Start.line, Start.column) <= self.Read.0
			&& (End.line, End.column) >= self.Read.1;

		match Contains {
			true => visit::visit_expr_await(self, Node),

			false => self.Found = true,
		}
	}
}

/// Whether the statements contain no effectful expression.
pub fn Effectless(Stmts:&[Stmt]) -> bool {
	let mut Walker = Effects { Found:false };

	for Statement in Stmts {
		Walker.visit_stmt(Statement);
	}

	!Walker.Found
}

/// The visitor that notices any effectful expression.
struct Effects {
	/// True once an effectful expression is seen.
	Found:bool,
}

impl<'ast> Visit<'ast> for Effects {
	fn visit_expr(&mut self, Node:&'ast Expr) {
		match self.Found {
			true => return,

			false => {},
		}

		match Effectful(Node) {
			true => self.Found = true,

			false => visit::visit_expr(self, Node),
		}
	}
}

/// Whether the read is evaluated before any effectful expression in `Use`:
/// no effectful expression ends before the read begins.
fn First(Use:&Stmt, Read:proc_macro2::Span) -> bool {
	let Start = Read.start();

	let mut Walker = Before { Found:false, Read:(Start.line, Start.column) };

	Walker.visit_stmt(Use);

	!Walker.Found
}

/// The visitor that notices an effectful expression before the read.
struct Before {
	/// True once an effectful expression ending before the read is seen.
	Found:bool,

	/// Line and column the read begins at.
	Read:(usize, usize),
}

impl<'ast> Visit<'ast> for Before {
	fn visit_expr(&mut self, Node:&'ast Expr) {
		match self.Found {
			true => return,

			false => {},
		}

		match Effectful(Node) {
			true => {
				let End = Node.span().end();

				match (End.line, End.column) <= self.Read {
					true => {
						self.Found = true;

						return;
					},

					false => {},
				}
			},

			false => {},
		}

		visit::visit_expr(self, Node);
	}
}

/// Whether evaluating the expression can have an observable effect or control
/// flow; a call to an allowlisted pure method or an expression macro is
/// treated as effect-free.
fn Effectful(E:&Expr) -> bool {
	match E {
		Expr::Call(_)
		| Expr::Await(_)
		| Expr::Index(_)
		| Expr::Try(_)
		| Expr::If(_)
		| Expr::Match(_)
		| Expr::Block(_)
		| Expr::Loop(_)
		| Expr::While(_)
		| Expr::ForLoop(_)
		| Expr::Unsafe(_)
		| Expr::Assign(_)
		| Expr::Return(_)
		| Expr::Break(_)
		| Expr::Continue(_)
		| Expr::Async(_)
		| Expr::Let(_) => true,

		Expr::MethodCall(Call) => !PureMethod(&Call.method.to_string()),

		Expr::Macro(Mac) => {
			!Mac.mac
				.path
				.segments
				.last()
				.map(|Each| MacroAllowed(&Each.ident.to_string()))
				.unwrap_or(false)
		},

		_ => false,
	}
}

/// Whether the statement's value can carry a borrow of the replacement out of
/// the statement: a `let` initialiser or a tail expression whose value is not
/// unit-like.
fn Escapes(Use:&Stmt) -> bool {
	match Use {
		Stmt::Local(_) => true,

		Stmt::Expr(Node, Semicolon) => {
			match Semicolon.is_some() {
				true => false,

				false => !UnitLike(Node) && !Owned(Node),
			}
		},

		_ => false,
	}
}

/// Whether the expression yields an owned value: a method in `OwnedMethod`
/// whose result cannot borrow the receiver, so a receiver borrow does not
/// outlive the statement.
fn Owned(E:&Expr) -> bool {
	match E {
		Expr::MethodCall(Call) => OwnedMethod(&Call.method.to_string()),

		Expr::Paren(Inner) => Owned(&Inner.expr),

		Expr::Await(Inner) => Owned(&Inner.base),

		_ => false,
	}
}

/// Methods whose result is owned, never a borrow of the receiver.
fn OwnedMethod(Name:&str) -> bool {
	matches!(
		Name,
		"unwrap_or"
			| "unwrap_or_default"
			| "unwrap_or_else"
			| "map"
			| "map_err"
			| "and_then"
			| "or"
			| "or_else"
			| "collect"
			| "to_string"
			| "to_owned"
			| "clone"
			| "len"
			| "is_empty"
			| "to_lowercase"
			| "to_uppercase"
			| "join"
			| "find_map"
			| "filter"
			| "filter_map"
	)
}

/// Whether the expression's value is unit-like: a block ending in a
/// semicolon, an empty block, an empty tuple, or a `match`/`if` whose
/// branches are unit-like.
fn UnitLike(E:&Expr) -> bool {
	match E {
		Expr::Block(Block) => UnitLikeBlock(&Block.block),

		Expr::Tuple(Tuple) => Tuple.elems.is_empty(),

		Expr::Match(Match) => Match.arms.iter().all(|Arm| UnitLike(&Arm.body)),

		Expr::If(If) => {
			let Then = UnitLikeBlock(&If.then_branch);

			let Else = match &If.else_branch {
				Some((_, Else)) => UnitLike(Else),

				None => true,
			};

			Then && Else
		},

		Expr::Paren(Paren) => UnitLike(&Paren.expr),

		_ => false,
	}
}

/// Whether the block yields unit: empty or its last statement is a
/// semicolon-terminated expression or a unit-like expression.
fn UnitLikeBlock(Block:&syn::Block) -> bool {
	match Block.stmts.last() {
		None => true,

		Some(Stmt::Expr(Node, Semicolon)) => {
			match Semicolon.is_some() {
				true => true,

				false => UnitLike(Node),
			}
		},

		Some(Stmt::Macro(Mac)) => Mac.semi_token.is_some(),

		_ => false,
	}
}

/// Methods that only borrow their receiver (`&self`): reading, cloning or
/// allocating, never consuming or mutating it.
///
/// Used where a method call on a protected name must leave the name alive:
/// `PureMethod` also lists consuming methods (`unwrap`, `into_iter`, `map`)
/// and `&mut self` methods (`as_mut`), which are safe inside an initialiser's
/// own chain but move or mutate the base when they sit in an intervening
/// statement.
pub(super) fn BorrowMethod(Name:&str) -> bool {
	matches!(
		Name,
		"to_string"
			| "to_owned"
			| "clone"
			| "as_str"
			| "as_ref"
			| "as_deref"
			| "len"
			| "is_empty"
			| "get"
			| "first"
			| "last"
			| "iter"
			| "contains"
			| "starts_with"
			| "ends_with"
			| "trim"
			| "trim_start"
			| "trim_end"
			| "split"
			| "splitn"
			| "split_whitespace"
			| "rsplit"
			| "replace"
			| "join"
			| "to_lowercase"
			| "to_uppercase"
			| "is_some"
			| "is_none"
			| "is_ok"
			| "is_err"
			| "as_slice"
			| "as_bytes"
			| "as_path"
			| "as_os_str"
			| "chars"
			| "bytes"
			| "lines"
			| "to_vec"
			| "to_path_buf"
			| "keys"
			| "values"
	)
}

/// Methods treated as effect-free: read-only or allocating standard methods.
pub(super) fn PureMethod(Name:&str) -> bool {
	matches!(
		Name,
		"to_string"
			| "to_owned"
			| "clone"
			| "as_str"
			| "as_ref"
			| "as_mut"
			| "as_deref"
			| "len"
			| "is_empty"
			| "get"
			| "first"
			| "last"
			| "iter"
			| "into_iter"
			| "unwrap"
			| "unwrap_or"
			| "unwrap_or_default"
			| "unwrap_or_else"
			| "expect"
			| "map"
			| "map_err"
			| "and_then"
			| "or_else"
			| "or"
			| "find_map"
			| "collect"
			| "filter"
			| "filter_map"
			| "any"
			| "all"
			| "contains"
			| "starts_with"
			| "ends_with"
			| "trim"
			| "trim_start"
			| "trim_end"
			| "split"
			| "splitn"
			| "split_whitespace"
			| "rsplit"
			| "replace"
			| "join"
			| "to_lowercase"
			| "to_uppercase"
			| "is_some"
			| "is_none"
			| "is_ok"
			| "is_err"
			| "as_slice"
			| "as_bytes"
			| "as_path"
			| "as_os_str"
			| "chars"
			| "bytes"
			| "lines"
			| "to_vec"
			| "to_path_buf"
			| "keys"
			| "values"
			| "cloned"
			| "copied"
			| "rev"
			| "enumerate"
			| "count"
			| "position"
			| "rposition"
			| "skip"
			| "take"
	)
}

/// Macros whose token stream is ordinary expressions, so an impure initialiser
/// may be spliced there when it evaluates first.
fn MacroAllowed(Name:&str) -> bool {
	matches!(
		Name,
		"json"
			| "format"
			| "vec"
			| "matches"
			| "print"
			| "println"
			| "eprint"
			| "eprintln"
			| "write"
			| "writeln"
			| "panic"
			| "assert"
			| "assert_eq"
			| "assert_ne"
			| "format_args"
			| "dev_log"
			| "log"
			| "debug"
			| "info"
			| "warn"
			| "error"
			| "trace"
	)
}
