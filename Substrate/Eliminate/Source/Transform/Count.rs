//! # Eliminate::Transform::Count: how often a name is read
//!
//! ## Contract
//!
//! - `Fn(Target:&str, Stmts:&[Stmt]) -> (usize, bool, bool, bool)`: count the
//!   reads of `Target` in `Stmts`, and report whether a read sits inside a
//!   closure or `async` body, whether one sits inside a loop body, and whether
//!   one sits inside a `move` closure (or `async` block) that captures it.
//! - `Block_Shadows(Stmts:&[Stmt], Target:&str) -> bool` and
//!   `Closure_Shadows(Closure:&ExprClosure, Target:&str) -> bool`: whether the
//!   block's statements or the closure's parameters re-declare `Target`.
//! - `MUST` stop counting at the first statement that re-declares `Target` in
//!   the same block, but count the reads in that binding's own initialiser,
//!   which still refers to the outer binding (mechanism: `IsTopLevelShadow`,
//!   `break`).
//! - `MUST` skip the statements after an inner block or closure re-declares
//!   `Target`, but count the shadowing binding's initialiser reads (mechanism:
//!   `IsTopLevelShadow` walk in `visit_block`, `Closure_Shadows`).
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

use proc_macro2::{TokenStream, TokenTree};
use syn::{
	Pat,
	Stmt,
	visit::{
		Visit,
		visit_block,
		visit_expr_async,
		visit_expr_closure,
		visit_expr_for_loop,
		visit_expr_loop,
		visit_expr_while,
	},
};

/// Count the reads of `Target` in `Stmts`.
///
/// Returns the count, whether a read sits inside a closure body, whether a
/// read sits inside a loop body, and whether a read sits inside a `move`
/// closure or `async` block.
pub fn Fn(Target:&str, Stmts:&[Stmt]) -> (usize, bool, bool, bool) {
	let mut Total = 0usize;

	let mut InClosure = false;

	let mut InLoop = false;

	let mut InMove = false;

	for Statement in Stmts {
		match IsTopLevelShadow(Statement, Target) {
			true => {
				// The shadowing binding's own initialiser still reads the
				// outer binding.
				if let Stmt::Local(Local) = Statement {
					if let Some(Init) = &Local.init {
						let mut Counter = ExprCounter {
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

		let mut Counter = ExprCounter {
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

/// Whether the statement re-declares `Target` at this scope depth.
fn IsTopLevelShadow(Stmt:&Stmt, Target:&str) -> bool {
	match Stmt {
		Stmt::Local(Local) => {
			match &Local.pat {
				Pat::Ident(Identifier) => Identifier.ident == Target,

				_ => false,
			}
		},

		_ => false,
	}
}

/// The visitor that counts one identifier.
struct ExprCounter<'a> {
	/// The identifier name being counted.
	Target:&'a str,

	/// How many reads have been seen so far.
	Count:usize,

	/// True when a read of the target sits inside a closure body.
	InClosure:bool,

	/// True when a read of the target sits inside a loop body.
	InLoop:bool,

	/// True when a read of the target sits inside a `move` closure or an
	/// `async` block that captures it.
	InMove:bool,

	/// True while the visitor is descending inside a loop body.
	InsideLoop:bool,
}

impl<'ast> Visit<'ast> for ExprCounter<'ast> {
	fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
		match Node.path.get_ident() {
			Some(Identifier) => {
				match Identifier == self.Target {
					true => {
						self.Count += 1;

						match self.InsideLoop {
							true => self.InLoop = true,

							false => {},
						}
					},

					false => {},
				}
			},

			None => {},
		}
	}

	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		let Found =
			CountIdentifiersInTokenStream(&Node.mac.tokens, self.Target);

		match Found > 0 {
			true => {
				self.Count += Found;

				match self.InsideLoop {
					true => self.InLoop = true,

					false => {},
				}
			},

			false => {},
		}
	}

	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		let Found =
			CountIdentifiersInTokenStream(&Node.mac.tokens, self.Target);

		match Found > 0 {
			true => {
				self.Count += Found;

				match self.InsideLoop {
					true => self.InLoop = true,

					false => {},
				}
			},

			false => {},
		}
	}

	fn visit_block(&mut self, Node:&'ast syn::Block) {
		for Statement in &Node.stmts {
			match IsTopLevelShadow(Statement, self.Target) {
				true => {
					// The shadowing binding's initialiser reads the outer
					// binding; later statements read the inner one.
					if let Stmt::Local(Local) = Statement {
						if let Some(Init) = &Local.init {
							self.visit_expr(&Init.expr);
						}
					}

					return;
				},

				false => {},
			}

			self.visit_stmt(Statement);
		}
	}

	fn visit_expr_closure(&mut self, Node:&'ast syn::ExprClosure) {
		match Closure_Shadows(Node, self.Target) {
			true => {},

			false => {
				let Before = self.Count;

				visit_expr_closure(self, Node);

				match self.Count > Before {
					true => {
						self.InClosure = true;

						match Node.capture.is_some() {
							true => self.InMove = true,

							false => {},
						}
					},

					false => {},
				}
			},
		}
	}

	/// An `async` block captures like a closure: moving a read into it changes
	/// when the initialiser runs and what it moves.
	fn visit_expr_async(&mut self, Node:&'ast syn::ExprAsync) {
		let Before = self.Count;

		visit_expr_async(self, Node);

		match self.Count > Before {
			true => {
				self.InClosure = true;

				self.InMove = true;
			},

			false => {},
		}
	}

	fn visit_expr_for_loop(&mut self, Node:&'ast syn::ExprForLoop) {
		let Saved = self.InsideLoop;

		self.InsideLoop = true;

		visit_expr_for_loop(self, Node);

		self.InsideLoop = Saved;
	}

	fn visit_expr_while(&mut self, Node:&'ast syn::ExprWhile) {
		let Saved = self.InsideLoop;

		self.InsideLoop = true;

		visit_expr_while(self, Node);

		self.InsideLoop = Saved;
	}

	fn visit_expr_loop(&mut self, Node:&'ast syn::ExprLoop) {
		let Saved = self.InsideLoop;

		self.InsideLoop = true;

		visit_expr_loop(self, Node);

		self.InsideLoop = Saved;
	}
}

/// Count the identifiers in a macro's token stream, descending into groups.
fn CountIdentifiersInTokenStream(Tokens:&TokenStream, Target:&str) -> usize {
	let mut Count = 0;

	for Tree in Tokens.clone() {
		match Tree {
			TokenTree::Ident(Identifier) if Identifier == Target => {
				Count += 1;
			},

			TokenTree::Group(Group) => {
				Count += CountIdentifiersInTokenStream(&Group.stream(), Target);
			},

			TokenTree::Literal(Literal) => {
				Count += CountIdentifierInFormatLiteral(
					&Literal.to_string(),
					Target,
				);
			},

			_ => {},
		}
	}

	Count
}

/// Count the implicit `{Target}` captures inside one format literal.
fn CountIdentifierInFormatLiteral(Literal:&str, Target:&str) -> usize {
	match Literal.starts_with('"') || Literal.starts_with('r') {
		true => {},

		false => return 0,
	}

	let Inner:&str = match Literal.starts_with('"') {
		true => &Literal[1..Literal.len().saturating_sub(1)],

		false => Literal,
	};

	let SearchFor = format!("{{{Target}");

	let mut Count = 0;

	let Bytes = Inner.as_bytes();

	let Pattern = SearchFor.as_bytes();

	let mut Position = 0usize;

	while Position + Pattern.len() <= Bytes.len() {
		match Bytes[Position..].starts_with(Pattern) {
			true => {
				let IsEscaped = Position > 0 && Bytes[Position - 1] == b'{';

				match IsEscaped {
					true => {},

					false => {
						let After = &Bytes[Position + Pattern.len()..];

						match After.first() {
							Some(Next) => {
								match *Next == b'}'
									|| *Next == b':'
									|| *Next == b'!'
								{
									true => Count += 1,

									false => {},
								}
							},

							None => {},
						}
					},
				}
			},

			false => {},
		}

		Position += 1;
	}

	Count
}

/// Whether any statement re-declares `Target`.
pub fn Block_Shadows(Stmts:&[Stmt], Target:&str) -> bool {
	Stmts.iter().any(|Statement| IsTopLevelShadow(Statement, Target))
}

/// Whether a closure parameter re-declares `Target`.
pub fn Closure_Shadows(Closure:&syn::ExprClosure, Target:&str) -> bool {
	Closure.inputs.iter().any(|Input| {
		match Input {
			Pat::Ident(Identifier) => Identifier.ident == Target,

			_ => false,
		}
	})
}

#[cfg(test)]
mod Tests {
	use super::*;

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
}
