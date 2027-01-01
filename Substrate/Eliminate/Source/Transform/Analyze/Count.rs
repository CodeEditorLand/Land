//! # Eliminate::Transform::Analyze::Count: how often a name is read
//!
//! ## Contract
//!
//! - `Fn(Target:&str, Stmts:&[Stmt]) -> (usize, bool, bool, bool)`: count the
//!   reads of `Target` in `Stmts`, and report whether a read sits inside a
//!   closure or `async` body, whether one sits inside a loop body, and whether
//!   one sits inside a `move` closure (or `async` block) that captures it.
//! - `Block_Shadows(Stmts:&[Stmt], Target:&str) -> bool` and
//!   `Closure_Shadows(Closure:&ExprClosure, Target:&str) -> bool`: whether the
//!   block's statements or the closure's parameters re-declare `Target`,
//!   including a typed, `mut`, by-ref or destructured pattern, a block-level
//!   item or a `use` import (mechanism: `Pat_Binds`).
//! - `MUST` stop counting at the first statement that re-declares `Target` in
//!   the same block, but count the reads in that binding's own initialiser,
//!   which still refers to the outer binding (mechanism: `IsTopLevelShadow`,
//!   `break`).
//! - `MUST` skip the statements after an inner block or closure re-declares
//!   `Target`, but count the shadowing binding's initialiser reads (mechanism:
//!   `IsTopLevelShadow` walk in `visit_block`, `Closure_Shadows`).
//! - `MUST` not count a read bound by a `match` arm pattern, a `for` pattern,
//!   an `if let` / `while let` condition or a `let` chain whose pattern binds
//!   `Target`; an `else` branch of `if let` is outside the binding's scope and
//!   is still walked (mechanism: `Pat_Binds`, `ExprCounter::Visit`).
//! - `MUST` count identifiers inside macro token streams and implicit
//!   `{Target}` format captures (mechanism: `CountIdentifiersInTokenStream`,
//!   `CountIdentifierInFormatLiteral`).
//!
//! ## Limits
//!
//! - Tracks bare paths and macro tokens only; a qualified path or a field name
//!   is not a read of `Target`.
//! - Reports loop and closure reads as flags; whether they forbid inlining is
//!   `Eligible`'s decision.
//! - Does not count a write or a borrow separately from a read.
//!
//! Implementation detail: `IsTopLevelShadow`, `ExprCounter`,
//! `CountIdentifiersInTokenStream` and `CountIdentifierInFormatLiteral` are
//! the walk this file alone performs; `Block_Shadows` and `Closure_Shadows`
//! are the exported predicates shared with `Find` and `Rewrite`.

/// Count the reads of `Target` in `Stmts`.
///
/// Returns the count, whether a read sits inside a closure body, whether a
/// read sits inside a loop body, and whether a read sits inside a `move`
/// closure or `async` block.
pub fn Fn(Target: &str, Stmts: &[Stmt]) -> (usize, bool, bool, bool) {
	// A block-level item named `Target` is in scope for the whole block, so
	// no statement in `Stmts` reads the outer binding.
	match Stmts
		.iter()
		.any(|Each| IsTopLevelShadow::Is_Item_Shadow(Each, Target))
	{
		true => return (0, false, false, false),

		false => {},
	}

	let mut Total = 0usize;

	let mut InClosure = false;

	let mut InLoop = false;

	let mut InMove = false;

	for Statement in Stmts {
		match IsTopLevelShadow::Fn(Statement, Target) {
			true => {
				// The shadowing binding's own initialiser still reads the
				// outer binding.
				if let Stmt::Local(Local) = Statement {
					if let Some(Init) = &Local.init {
						let mut Counter = ExprCounter::CountExprCounter {
							Count: 0,

							InClosure: false,

							InLoop: false,

							InMove: false,

							InsideLoop: false,

							Target,
						};

						Counter.visit_expr(&Init.expr);

						Total += Counter.Count;

						match Counter.InClosure {
							true => InClosure = true,

							false => {},
						}

						match Counter.InLoop {
							true => InLoop = true,

							false => {},
						}

						match Counter.InMove {
							true => InMove = true,

							false => {},
						}
					}
				}

				break;
			},

			false => {},
		}

		// A block-level item is its own scope and cannot capture an outer
		// local, so a name inside it never reads the outer binding.
		match Statement {
			Stmt::Item(_) => continue,

			_ => {},
		}

		let mut Counter = ExprCounter::CountExprCounter {
			Count: 0,

			InClosure: false,

			InLoop: false,

			InMove: false,

			InsideLoop: false,

			Target,
		};

		Counter.visit_stmt(Statement);

		Total += Counter.Count;

		match Counter.InClosure {
			true => InClosure = true,

			false => {},
		}

		match Counter.InLoop {
			true => InLoop = true,

			false => {},
		}

		match Counter.InMove {
			true => InMove = true,

			false => {},
		}
	}

	(Total, InClosure, InLoop, InMove)
}

pub mod Block_Shadows;

pub mod Closure_Shadows;

pub(crate) mod CountIdentifierInFormatLiteral;

pub(crate) mod CountIdentifiersInTokenStream;

mod ExprCounter;

pub mod Pat_Binds;

mod IsTopLevelShadow;

#[cfg(test)]
mod Tests {
	/// Parse `Source` and return the statements of its first function body.
	fn Stmts(Source: &str) -> Vec<Stmt> {
		let File: syn::File = syn::parse_str(Source).expect("parse");

		match &File.items[0] {
			syn::Item::Fn(Found) => Found.block.stmts.clone(),

			_ => vec![],
		}
	}

	/// Identifier read counting is additive over expression, macro, closure and
	/// loop positions, and stops at every binding form that shadows the name.
	#[test]
	fn Count_Identifier_Reads_With_Scope_Closure_Loop_And_Macro_Laws() {
		let Cases: &[(&str, &str, usize, bool, bool)] = &[
			("single use", "fn f() { let X = 1; g(X); }", "X", 1, false, false),
			(
				"multi use",
				"fn f() { let X = foo(); bar(X); baz(X); }",
				"X",
				2,
				false,
				false,
			),
			("zero use", "fn f() { let X = 1; g(1); }", "X", 0, false, false),
			(
				"shadow stops",
				"fn f() { let X = 1; f(X); let X = 2; g(X); }",
				"X",
				1,
				false,
				false,
			),
			(
				"macro counts",
				r#"fn f() { let URI = "x"; dev_log!("{}", URI); }"#,
				"URI",
				1,
				false,
				false,
			),
			(
				"macro and expression",
				r#"fn f() { let URI = "x"; dev_log!("{}", URI); let _ = URL::parse(URI); }"#,
				"URI",
				2,
				false,
				false,
			),
			(
				"macro only",
				r#"fn f() { let DataString = compute(); emit(json!({ "data": DataString })); }"#,
				"DataString",
				1,
				false,
				false,
			),
			(
				"macro double",
				r#"fn f() { let X = val(); json!({ "a": X, "b": X }); }"#,
				"X",
				2,
				false,
				false,
			),
			(
				"closure capture",
				"fn f() { let X = heavy(); let F = move || X; call(F); }",
				"X",
				1,
				true,
				false,
			),
			(
				"shadow initializer reads outer",
				"fn f() { let X = 1; { let X = X + 1; g(X); } }",
				"X",
				1,
				false,
				false,
			),
			(
				"inner block shadow",
				"fn f() { let X = 1; { let X = 2; g(X); } }",
				"X",
				0,
				false,
				false,
			),
			(
				"closure parameter shadow",
				"fn f() { let X = 5; let _ = |X| X + 1; g(0); }",
				"X",
				0,
				false,
				false,
			),
			(
				"typed mut shadow",
				"fn f() { let X = 5; { let mut X: i32 = 2; g(X); } }",
				"X",
				0,
				false,
				false,
			),
			(
				"destructured shadow",
				"fn f() { let X = 5; { let (X, Y) = pair(); g(X); h(Y); } }",
				"X",
				0,
				false,
				false,
			),
			(
				"match arm shadow",
				"fn f() { let X = 5; match opt() { Some(X) => g(X), None => {} } }",
				"X",
				0,
				false,
				false,
			),
			(
				"if let shadow else counted",
				"fn f() { let X = 5; if let Some(X) = opt() { g(X); } else { h(X); } }",
				"X",
				1,
				false,
				false,
			),
			(
				"while let shadow",
				"fn f() { let X = 5; while let Some(X) = next() { g(X); } }",
				"X",
				0,
				false,
				false,
			),
			(
				"for pattern shadow iterable counted",
				"fn f() { let X = 5; for X in items(X) { g(X); } }",
				"X",
				1,
				false,
				false,
			),
			(
				"closure typed parameter shadow",
				"fn f() { let X = 5; apply(|X: i32| g(X)); }",
				"X",
				0,
				false,
				false,
			),
			(
				"use import shadow",
				"fn f() { let X = 5; { use other::X; g(X); } }",
				"X",
				0,
				false,
				false,
			),
			(
				"block const shadow",
				"fn f() { let X = 5; { const X: i32 = 2; g(X); } }",
				"X",
				0,
				false,
				false,
			),
			(
				"nested fn parameter",
				"fn f() { let X = 5; fn helper(X: i32) { g(X); } }",
				"X",
				0,
				false,
				false,
			),
			(
				"for loop body",
				"fn f() { let X = expensive(); for _ in &v { process(X); } }",
				"X",
				1,
				false,
				true,
			),
			(
				"while loop body",
				"fn f() { let X = expensive(); while cond { process(X); } }",
				"X",
				1,
				false,
				true,
			),
			(
				"loop expr body",
				"fn f() { let X = expensive(); loop { process(X); break; } }",
				"X",
				1,
				false,
				true,
			),
			(
				"outside loop",
				"fn f() { let X = 1; g(X); }",
				"X",
				1,
				false,
				false,
			),
			(
				"inside and outside loop",
				"fn f() { let X = val(); g(X); for _ in &v { h(X); } }",
				"X",
				2,
				false,
				true,
			),
			(
				"implicit capture",
				r#"fn f() { let X = 5; println!("{X}"); }"#,
				"X",
				1,
				false,
				false,
			),
			(
				"mixed implicit and explicit",
				r#"fn f() { let X = 5; println!("{}", X); println!("{X}"); }"#,
				"X",
				2,
				false,
				false,
			),
			(
				"two implicit captures",
				r#"fn f() { let X = 5; log!("{X}"); log!("{X}"); }"#,
				"X",
				2,
				false,
				false,
			),
			(
				"implicit capture with plain use",
				r#"fn f() { let URI = compute_uri(); log!("{URI}"); URL::parse(URI); }"#,
				"URI",
				2,
				false,
				false,
			),
			(
				"two uses in same call",
				"fn f() { let X = foo(); bar(X, X); }",
				"X",
				2,
				false,
				false,
			),
		];

		for &(Label, Source, Name, Expected, Expected_Closure, Expected_Loop) in
			Cases
		{
			let S = Stmts(Source);

			let (Count, InClosure, InLoop, _) = Fn(Name, &S[1..]);

			assert_eq!(Count, Expected, "{Label}");

			assert_eq!(InClosure, Expected_Closure, "{Label} closure flag");

			assert_eq!(InLoop, Expected_Loop, "{Label} loop flag");
		}
	}

	/// Format-literal capture counting follows the closed capture grammar:
	/// braces escape, specs and alternatives stay one capture, longer names do
	/// not match a prefix.
	#[test]
	fn Count_Format_Literal_Captures_By_Closed_Capture_Grammar() {
		for (Literal, Expected) in [
			(r#""{X}""#, 1),
			(r#""{X:.2}""#, 1),
			(r#""{X!r:}""#, 1),
			(r#""{X} and {X}""#, 2),
			(r#""{{X}}""#, 0),
			(r#""42""#, 0),
			(r#""{XY}""#, 0),
		] {
			assert_eq!(
				CountIdentifierInFormatLiteral(Literal, "X"),
				Expected,
				"{Literal}"
			);
		}
	}

	use super::{
		CountIdentifierInFormatLiteral::Fn as CountIdentifierInFormatLiteral,
		*,
	};
}

use syn::{Stmt, visit::Visit};
