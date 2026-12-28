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
pub fn Fn(Target:&str, Stmts:&[Stmt]) -> (usize, bool, bool, bool) {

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
						let mut Counter = ExprCounter::Struct {
							Count:0,

							InClosure:false,

							InLoop:false,

							InMove:false,

							InsideLoop:false,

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

		let mut Counter = ExprCounter::Struct {
			Count:0,

			InClosure:false,

			InLoop:false,

			InMove:false,

			InsideLoop:false,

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
	fn Stmts(Source:&str) -> Vec<Stmt> {
		let File:syn::File = syn::parse_str(Source).expect("parse");

		match &File.items[0] {
			syn::Item::Fn(Found) => Found.block.stmts.clone(),

			_ => vec![],
		}
	}

	/// One expression read is counted once, outside closures and loops.
	#[test]
	fn SingleUse() {
		let S = Stmts("fn f() { let X = 1; g(X); }");

		let (Count, InClosure, InLoop, _) = Fn("X", &S[1..]);

		assert_eq!(Count, 1);

		assert!(!InClosure);

		assert!(!InLoop);
	}

	/// Two expression reads are counted as two.
	#[test]
	fn MultiUse() {
		let S = Stmts("fn f() { let X = foo(); bar(X); baz(X); }");

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 2);
	}

	/// A binding that is never read counts zero.
	#[test]
	fn ZeroUse() {
		let S = Stmts("fn f() { let X = 1; g(1); }");

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 0);
	}

	/// Counting stops at a statement that re-declares the name.
	#[test]
	fn ShadowStops() {
		let S = Stmts("fn f() { let X = 1; f(X); let X = 2; g(X); }");

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 1);
	}

	/// An identifier token in a macro stream counts as one read.
	#[test]
	fn MacroCountsAsUse() {
		let S = Stmts(r#"fn f() { let URI = "x"; dev_log!("{}", URI); }"#);

		let (Count, ..) = Fn("URI", &S[1..]);

		assert_eq!(Count, 1);
	}

	/// A macro read and an expression read count as two.
	#[test]
	fn MacroAndExprBothCounted() {
		let S = Stmts(
			r#"fn f() {
                let URI = "x";
                dev_log!("{}", URI);
                let _ = URL::parse(URI);
            }"#,
		);

		let (Count, ..) = Fn("URI", &S[1..]);

		assert_eq!(Count, 2, "URI used in macro + expression counts as 2");
	}

	/// A name read only inside a `json!` body counts once.
	#[test]
	fn MacroOnlyUse() {
		let S = Stmts(
			r#"fn f() {
                let DataString = compute();
                emit(json!({ "data": DataString }));
            }"#,
		);

		let (Count, ..) = Fn("DataString", &S[1..]);

		assert_eq!(Count, 1);
	}

	/// Two reads inside one macro stream count as two.
	#[test]
	fn MacroDoubleUse() {
		let S = Stmts(
			r#"fn f() {
                let X = val();
                json!({ "a": X, "b": X });
            }"#,
		);

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 2);
	}

	/// A read inside a closure body sets the closure flag.
	#[test]
	fn ClosureCaptureDetected() {
		let S =
			Stmts("fn f() { let X = heavy(); let F = move || X; call(F); }");

		let (Count, InClosure, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 1);

		assert!(InClosure, "X used inside closure sets InClosure");
	}

	/// A shadowing binding's own initialiser counts as a read of the outer
	/// binding.
	#[test]
	fn ShadowInitializerReadsOuter() {
		let S = Stmts(
			r#"fn f() {
                let X = 1;
                { let X = X + 1; g(X); }
            }"#,
		);

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 1);
	}

	/// A read inside an inner block that shadows the name counts zero.
	#[test]
	fn InnerBlockShadowSkipped() {
		let S = Stmts(
			r#"fn f() {
                let X = 1;
                { let X = 2; g(X); }
            }"#,
		);

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 0);
	}

	/// A closure parameter that shadows the name counts zero and sets no flag.
	#[test]
	fn ClosureParamShadowSkipped() {
		let S = Stmts("fn f() { let X = 5; let _ = |X| X + 1; g(0); }");

		let (Count, InClosure, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 0);

		assert!(!InClosure);
	}

	/// A typed `mut` binding shadows the outer name just like a plain one.
	#[test]
	fn TypedMutShadowSkipped() {
		let S = Stmts(
			r#"fn f() {
                let X = 5;
                { let mut X: i32 = 2; g(X); }
            }"#,
		);

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 0, "a typed mut binding shadows the outer name");
	}

	/// A destructuring `let` that binds the name shadows the outer name.
	#[test]
	fn DestructuredShadowSkipped() {
		let S = Stmts(
			r#"fn f() {
                let X = 5;
                { let (X, Y) = pair(); g(X); h(Y); }
            }"#,
		);

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 0, "a tuple pattern binding shadows the outer name");
	}

	/// A `match` arm pattern that binds the name shadows it in the arm body.
	#[test]
	fn MatchArmShadowSkipped() {
		let S = Stmts(
			r#"fn f() {
                let X = 5;
                match opt() { Some(X) => g(X), None => {} }
            }"#,
		);

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 0, "a match arm binding shadows the outer name");
	}

	/// An `if let` pattern that binds the name shadows it in the then-branch,
	/// while the else-branch still reads the outer name.
	#[test]
	fn IfLetShadowSkippedButElseCounted() {
		let S = Stmts(
			r#"fn f() {
                let X = 5;
                if let Some(X) = opt() { g(X); } else { h(X); }
            }"#,
		);

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 1, "only the else-branch reads the outer name");
	}

	/// A `while let` pattern that binds the name shadows the condition and
	/// body.
	#[test]
	fn WhileLetShadowSkipped() {
		let S = Stmts(
			r#"fn f() {
                let X = 5;
                while let Some(X) = next() { g(X); }
            }"#,
		);

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 0, "a while-let binding shadows the outer name");
	}

	/// A `for` pattern that binds the name shadows the loop body, while the
	/// iterable is still evaluated in the outer scope.
	#[test]
	fn ForPatternShadowSkippedButIterableCounted() {
		let S = Stmts(
			r#"fn f() {
                let X = 5;
                for X in items(X) { g(X); }
            }"#,
		);

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 1, "only the iterable reads the outer name");
	}

	/// A closure with a typed parameter that binds the name shadows it.
	#[test]
	fn ClosureTypedParamShadowSkipped() {
		let S = Stmts("fn f() { let X = 5; apply(|X: i32| g(X)); }");

		let (Count, InClosure, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 0);

		assert!(!InClosure);
	}

	/// A block-level `use` import or item with the name shadows the outer name.
	#[test]
	fn BlockItemAndUseShadowSkipped() {
		let Imported = Stmts(
			r#"fn f() {
                let X = 5;
                { use other::X; g(X); }
            }"#,
		);

		let (Count, ..) = Fn("X", &Imported[1..]);

		assert_eq!(Count, 0, "a use import shadows the outer name");

		let Item = Stmts(
			r#"fn f() {
                let X = 5;
                { const X: i32 = 2; g(X); }
            }"#,
		);

		let (Count, ..) = Fn("X", &Item[1..]);

		assert_eq!(Count, 0, "a block const item shadows the outer name");
	}

	/// A nested `fn` item cannot capture the outer local; its parameter with
	/// the same name is a different binding.
	#[test]
	fn NestedFnParameterNotCounted() {
		let S = Stmts("fn f() { let X = 5; fn helper(X: i32) { g(X); } }");

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 0, "a nested fn parameter is not the outer local");
	}

	/// A read inside a `for` body sets the loop flag.
	#[test]
	fn LoopBodySetsInLoop() {
		let S = Stmts(
			r#"fn f() {
                let X = expensive();
                for _ in &v { process(X); }
            }"#,
		);

		let (Count, _, InLoop, _) = Fn("X", &S[1..]);

		assert_eq!(Count, 1);

		assert!(InLoop, "X used inside for body sets InLoop");
	}

	/// A read inside a `while` body sets the loop flag.
	#[test]
	fn WhileBodySetsInLoop() {
		let S = Stmts(
			r#"fn f() {
                let X = expensive();
                while cond { process(X); }
            }"#,
		);

		let (Count, _, InLoop, _) = Fn("X", &S[1..]);

		assert_eq!(Count, 1);

		assert!(InLoop, "X used inside while body sets InLoop");
	}

	/// A read inside a `loop` body sets the loop flag.
	#[test]
	fn LoopExprBodySetsInLoop() {
		let S = Stmts(
			r#"fn f() {
                let X = expensive();
                loop { process(X); break; }
            }"#,
		);

		let (Count, _, InLoop, _) = Fn("X", &S[1..]);

		assert_eq!(Count, 1);

		assert!(InLoop, "X used inside loop body sets InLoop");
	}

	/// A read outside any loop leaves the loop flag unset.
	#[test]
	fn OutsideLoopNotFlagged() {
		let S = Stmts("fn f() { let X = 1; g(X); }");

		let (_, _, InLoop, _) = Fn("X", &S[1..]);

		assert!(!InLoop);
	}

	/// A read outside and inside a loop counts two and sets the loop flag.
	#[test]
	fn UsedInsideAndOutsideLoop() {
		let S = Stmts(
			r#"fn f() {
                let X = val();
                g(X);
                for _ in &v { h(X); }
            }"#,
		);

		let (Count, _, InLoop, _) = Fn("X", &S[1..]);

		assert_eq!(Count, 2);

		assert!(InLoop);
	}

	/// A bare `{X}` capture in a literal counts once.
	#[test]
	fn FormatLiteralBasicCapture() {
		assert_eq!(CountIdentifierInFormatLiteral("\"{X}\"", "X"), 1);
	}

	/// A capture with a format specifier counts once.
	#[test]
	fn FormatLiteralWithSpec() {
		assert_eq!(CountIdentifierInFormatLiteral("\"{X:.2}\"", "X"), 1);
	}

	/// A capture with a trailing `!` counts once.
	#[test]
	fn FormatLiteralWithAlt() {
		assert_eq!(CountIdentifierInFormatLiteral("\"{X!r:}\"", "X"), 1);
	}

	/// Two captures of the same name in one literal count two.
	#[test]
	fn FormatLiteralTwoCaptures() {
		assert_eq!(CountIdentifierInFormatLiteral("\"{X} and {X}\"", "X"), 2);
	}

	/// An escaped `{{X}}` is not a capture.
	#[test]
	fn FormatLiteralEscapedBraceNotCounted() {
		assert_eq!(CountIdentifierInFormatLiteral("\"{{X}}\"", "X"), 0);
	}

	/// A numeric literal carries no capture.
	#[test]
	fn FormatLiteralNumericNotCounted() {
		assert_eq!(CountIdentifierInFormatLiteral("42", "X"), 0);
	}

	/// A longer capture name that starts with the target is not a capture of
	/// the target.
	#[test]
	fn FormatLiteralSubstringNotCounted() {
		assert_eq!(CountIdentifierInFormatLiteral("\"{XY}\"", "X"), 0);
	}

	/// A single implicit `{X}` capture in a `println!` counts once.
	#[test]
	fn ImplicitCaptureSingleUse() {
		let S = Stmts(r#"fn f() { let X = 5; println!("{X}"); }"#);

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 1, "implicit capture {{X}} counts as one use");
	}

	/// An explicit and an implicit capture count as two.
	#[test]
	fn MixedImplicitAndExplicitCounts() {
		let S = Stmts(
			r#"fn f() {
                let X = 5;
                println!("{}", X);
                println!("{X}");
            }"#,
		);

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 2, "old-style + implicit capture counts as 2");
	}

	/// Two separate implicit captures count two.
	#[test]
	fn TwoImplicitCaptures() {
		let S = Stmts(
			r#"fn f() {
                let X = 5;
                log!("{X}");
                log!("{X}");
            }"#,
		);

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 2);
	}

	/// An implicit capture plus a plain use counts as multi-use.
	#[test]
	fn ImplicitCaptureWithPlainUseIsMulti() {
		let S = Stmts(
			r#"fn f() {
                let URI = compute_uri();
                log!("{URI}");
                URL::parse(URI);
            }"#,
		);

		let (Count, ..) = Fn("URI", &S[1..]);

		assert_eq!(Count, 2);
	}

	/// Reads in two separate statements count two.
	#[test]
	fn TwoSeparateStmtsMultiUse() {
		let S = Stmts("fn f() { let X = foo(); bar(X); baz(X); }");

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 2);
	}

	/// Two reads in the same call count two.
	#[test]
	fn TwoUsesInSameCall() {
		let S = Stmts("fn f() { let X = foo(); bar(X, X); }");

		let (Count, ..) = Fn("X", &S[1..]);

		assert_eq!(Count, 2);
	}

	use super::{
		CountIdentifierInFormatLiteral::Fn as CountIdentifierInFormatLiteral,
		*,
	};
}

use syn::{Stmt, visit::Visit};
