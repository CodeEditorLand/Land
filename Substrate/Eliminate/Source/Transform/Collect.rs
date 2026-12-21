//! # Eliminate::Transform::Collect: the structural filter
//!
//! ## Contract
//!
//! - `Fn(Block:&Block, InlineComments:bool) -> Vec<Candidate::Struct>`: return
//!   every value binding in `Block` that is structurally eligible, in statement
//!   order: a `let` or a block-level `const`.
//! - `MUST` accept only a `Stmt::Local` with an initialiser, a plain
//!   `Pat::Ident` (or a `Pat::Type` wrapping one) without `by_ref`,
//!   `mutability` or `subpat`, no diverging `else`, and at least one statement
//!   after it, or a `Stmt::Item(Item::Const)` without generics and with an
//!   expression and a type (mechanism: `match`, `filter`, `filter_map`).
//! - `MUST` carry a binding's type annotation into `Candidate::Struct::Type` so
//!   the inliner can wrap the replacement (mechanism: `Pat::Type` match).
//! - `MUST` skip an attributed binding unless `InlineComments` is set
//!   (mechanism: `match` on `!InlineComments && !Local.attrs.is_empty()`).
//! - `MUST` skip the synthetic `Eliminated` binding a typed replacement emits,
//!   so the typed block is never inlined into itself (mechanism: `Identifier ==
//!   "Eliminated"` match).
//!
//! ## Limits
//!
//! - Decides structure only; whether the binding is read once and may move is
//!   `Eligible`'s question.
//! - Does not validate that the annotation is legal at the use site; `Splice`
//!   refuses a typed binding used as a format capture.

use syn::{Block, Pat, Stmt};

use super::Candidate;

/// Every structurally eligible `let` binding in the block.
pub fn Fn(Block:&Block, InlineComments:bool) -> Vec<Candidate::Struct> {
	let Length = Block.stmts.len();

	Block
		.stmts
		.iter()
		.enumerate()
		// A candidate needs at least one statement after it.
		.filter(|(Index, _)| *Index + 1 < Length)
		.filter_map(|(Index, Statement)| {
			let (Identifier, Initializer, Type) = match Statement {
				Stmt::Local(Local) => {
					// Skip an attributed let unless the caller opted in.
					match !InlineComments && !Local.attrs.is_empty() {
						true => return None,

						false => {},
					}

					// It must have an initialiser.
					let Initializer = match &Local.init {
						Some(Initializer) => Initializer,

						None => return None,
					};

					// A diverging pattern is never inlined.
					match Initializer.diverge.is_some() {
						true => return None,

						false => {},
					}

					// The pattern must be a plain identifier, optionally
					// wrapped in a type annotation; the annotation is carried
					// to the use site.
					let (Pattern, Type) = match &Local.pat {
						Pat::Ident(Identifier) => (Identifier, None),

						Pat::Type(Typed) => {
							match &*Typed.pat {
								Pat::Ident(Identifier) => {
									(Identifier, Some((*Typed.ty).clone()))
								},

								_ => return None,
							}
						},

						_ => return None,
					};

					let Qualified = Pattern.by_ref.is_some()
						|| Pattern.mutability.is_some()
						|| Pattern.subpat.is_some();

					match Qualified {
						true => return None,

						false => {},
					}

					// The typed replacement's own binding is synthetic;
					// inlining it again would recurse.
					match Pattern.ident == "Eliminated" {
						true => return None,

						false => {},
					}

					(Pattern.ident.to_string(), *Initializer.expr.clone(), Type)
				},

				// A block-level `const` is a value binding like a `let`: its
				// single read receives the constant expression, its type kept.
				Stmt::Item(syn::Item::Const(Item)) => {
					match !InlineComments && !Item.attrs.is_empty() {
						true => return None,

						false => {},
					}

					match !Item.generics.params.is_empty()
						|| Item.ident == "Eliminated"
					{
						true => return None,

						false => {},
					}

					(
						Item.ident.to_string(),
						(*Item.expr).clone(),
						Some((*Item.ty).clone()),
					)
				},

				_ => return None,
			};

			Some(Candidate::Struct {
				Identifier,

				Initializer,

				StmtIndex:Index,

				Type,
			})
		})
		.collect()
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// Parse `Source` and return the candidates of its first function body.
	fn CollectFrom(Source:&str) -> Vec<Candidate::Struct> {
		let File:syn::File = syn::parse_str(Source).expect("parse");

		// The first function body is the one under test.
		for Item in &File.items {
			match Item {
				syn::Item::Fn(Found) => return Fn(&Found.block, false),

				_ => {},
			}
		}

		vec![]
	}

	/// A plain single-use `let` is a candidate.
	#[test]
	fn SimpleLetIsCandidate() {
		let Candidates = CollectFrom("fn f() { let X = 5; f(X); }");

		assert_eq!(Candidates.len(), 1);

		assert_eq!(Candidates[0].Identifier, "X");
	}

	/// A `mut` binding is not a candidate.
	#[test]
	fn MutLetExcluded() {
		let Candidates = CollectFrom("fn f() { let mut X = 5; f(X); }");

		assert!(Candidates.is_empty());
	}

	/// A typed binding is a candidate and carries its annotation.
	#[test]
	fn TypedLetExcluded() {
		let Candidates = CollectFrom("fn f() { let X: i32 = 5; g(X); }");

		assert_eq!(Candidates.len(), 1);

		assert!(Candidates[0].Type.is_some());
	}

	/// A destructured pattern is not a candidate.
	#[test]
	fn DestructuringExcluded() {
		let Candidates = CollectFrom("fn f() { let (A, B) = pair; f(A); }");

		assert!(Candidates.is_empty());
	}

	/// A block-level `const` is a candidate and carries its type.
	#[test]
	fn BlockConstIsCandidate() {
		let Candidates = CollectFrom("fn f() { const N: usize = 5; g(N); }");

		assert_eq!(Candidates.len(), 1);

		assert_eq!(Candidates[0].Identifier, "N");

		assert!(Candidates[0].Type.is_some());
	}

	/// A binding without an initialiser is not a candidate.
	#[test]
	fn NoInitExcluded() {
		let Candidates = CollectFrom("fn f() { let X: i32; X = 5; f(X); }");

		assert!(Candidates.is_empty());
	}

	/// The last statement in a block is not a candidate.
	#[test]
	fn LastStmtExcluded() {
		// X is the last statement: nothing follows to inline into.
		let Candidates = CollectFrom("fn f() { f(1); let X = 5; }");

		assert!(Candidates.is_empty());
	}

	/// A `let ... else` binding is not a candidate.
	#[test]
	fn LetElseExcluded() {
		let Candidates = CollectFrom(
			r#"fn f() {
                let Ok(X) = foo() else { return; };
                f(X);
            }"#,
		);

		assert!(Candidates.is_empty());
	}

	/// Two eligible bindings are reported in statement order.
	#[test]
	fn TwoConsecutiveCandidates() {
		let Candidates = CollectFrom(
			r#"fn f() {
                let A = 1;
                let B = A + 1;
                g(B);
            }"#,
		);

		assert_eq!(Candidates.len(), 2);

		assert_eq!(Candidates[0].Identifier, "A");

		assert_eq!(Candidates[1].Identifier, "B");
	}

	/// An attributed binding is skipped unless `InlineComments` is set.
	#[test]
	fn AttributedLetExcludedByDefault() {
		let Candidates = CollectFrom(
			r#"fn f() {
                #[allow(unused)]
                let X = 5;
                g(X);
            }"#,
		);

		assert!(Candidates.is_empty());
	}

	/// An attributed binding is a candidate when `InlineComments` is set.
	#[test]
	fn AttributedLetIncludedWhenOptIn() {
		let File:syn::File = syn::parse_str(
			r#"fn f() {
                #[allow(unused)]
                let X = 5;
                g(X);
            }"#,
		)
		.unwrap();

		let Block = match &File.items[0] {
			syn::Item::Fn(Found) => &Found.block,

			_ => panic!(),
		};

		let Candidates = Fn(Block, true);

		assert_eq!(Candidates.len(), 1);
	}
}
