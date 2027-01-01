//! # Eliminate::Transform::Decide::Collect: the structural filter
//!
//! ## Contract
//!
//! - `Fn(Block:&Block, InlineComments:bool) ->
//!   Vec<Candidate::DecideCandidate>`: return every value binding in `Block`
//!   that is structurally eligible, in statement order: a `let` or a
//!   block-level `const`.
//! - `MUST` accept only a `Stmt::Local` with an initialiser, a plain
//!   `Pat::Ident` (or a `Pat::Type` wrapping one) without `by_ref`,
//!   `mutability` or `subpat`, no diverging `else`, and at least one statement
//!   after it, or a `Stmt::Item(Item::Const)` without generics and with an
//!   expression and a type (mechanism: `match`, `filter`, `filter_map`).
//! - `MUST` carry a binding's type annotation into
//!   `Candidate::DecideCandidate::Type` so the inliner can wrap the replacement
//!   (mechanism: `Pat::Type` match).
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

/// Every structurally eligible `let` binding in the block.
pub fn Fn(
	Block: &Block,

	InlineComments: bool,
) -> Vec<Candidate::DecideCandidate> {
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

					match Pattern.by_ref.is_some()
						|| Pattern.mutability.is_some()
						|| Pattern.subpat.is_some()
					{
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

			Some(Candidate::DecideCandidate {
				Identifier,

				Initializer,

				StmtIndex: Index,

				Type,
			})
		})
		.collect()
}

#[cfg(test)]
mod Tests {
	/// Parse `Source` and return the candidates of its first function body.
	fn CollectFrom(Source: &str) -> Vec<Candidate::DecideCandidate> {
		let File: syn::File = syn::parse_str(Source).expect("parse");

		// The first function body is the one under test.
		for Item in &File.items {
			match Item {
				syn::Item::Fn(Found) => return Fn(&Found.block, false),

				_ => {},
			}
		}

		vec![]
	}

	/// Eligible single-use bindings are selected in statement order and carry
	/// their identifier, type annotation and initializer.
	#[test]
	fn Select_Eligible_Single_Use_Bindings_In_Statement_Order() {
		let Plain = CollectFrom("fn f() { let X = 5; f(X); }");

		assert_eq!(Plain.len(), 1);

		assert_eq!(Plain[0].Identifier, "X");

		let Typed = CollectFrom("fn f() { let X: i32 = 5; g(X); }");

		assert_eq!(Typed.len(), 1);

		assert!(Typed[0].Type.is_some());

		let Const = CollectFrom("fn f() { const N: usize = 5; g(N); }");

		assert_eq!(Const.len(), 1);

		assert_eq!(Const[0].Identifier, "N");

		assert!(Const[0].Type.is_some());

		let Ordered = CollectFrom("fn f() { let A = 1; let B = A + 1; g(B); }");

		assert_eq!(Ordered.len(), 2);

		assert_eq!(Ordered[0].Identifier, "A");

		assert_eq!(Ordered[1].Identifier, "B");
	}

	/// Mut, destructured, uninitialised, last-statement, let-else and
	/// attributed-by-default bindings are never candidates.
	#[test]
	fn Exclude_Ineligible_Bindings() {
		for Source in [
			"fn f() { let mut X = 5; f(X); }",
			"fn f() { let (A, B) = pair; f(A); }",
			"fn f() { let X: i32; X = 5; f(X); }",
			"fn f() { f(1); let X = 5; }",
			r#"fn f() { let Ok(X) = foo() else { return; }; f(X); }"#,
			r#"fn f() { #[allow(unused)] let X = 5; g(X); }"#,
		] {
			assert!(CollectFrom(Source).is_empty(), "{Source}");
		}
	}

	/// An attributed binding becomes eligible when `InlineComments` is opted
	/// in; the canonical Options row projects and validates the same option.
	#[test]
	fn Accept_Attributed_Binding_When_Inline_Comments_Enabled() {
		let File: syn::File =
			syn::parse_str(r#"fn f() { #[allow(unused)] let X = 5; g(X); }"#)
				.unwrap();

		let Candidates = Fn(
			match &File.items[0] {
				syn::Item::Fn(Found) => &Found.block,

				_ => panic!(),
			},
			true,
		);

		assert_eq!(Candidates.len(), 1);

		assert_eq!(Candidates[0].Identifier, "X");

		let Options = crate::Contract::Options::New::With_Inline_Comments();

		let Row = Options.clone();

		assert!(Row.Validate().is_ok());

		assert_eq!(Row.Body.InlineComments, Options.Body.InlineComments);

		assert_eq!(Row.Body.MaxSize, Options.Body.MaxSize);
	}

	use super::*;
}

use syn::{Block, Pat, Stmt};

use super::Candidate;
