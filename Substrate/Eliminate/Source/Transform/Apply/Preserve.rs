//! # Eliminate::Transform::Apply::Preserve: inlining without reformatting
//!
//! ## Contract
//!
//! - `Fn(Source:&str, Options:&Contract::Options::Struct) ->
//!   Contract::Result::Type<Option<String>>`: inline single-use bindings
//!   without reformatting the file; `Ok(None)` when nothing was inlined.
//! - `Counted::Fn(Source:&str, Options:&Contract::Options::Struct) ->
//!   Contract::Result::Type<(Option<String>, usize)>`: the same pass, paired
//!   with the number of bindings removed.
//! - `MUST` repeat `PreservePass::Fn` until it returns `None` (mechanism:
//!   `loop`), and `MUST` accept a candidate only when it re-parses with
//!   `syn::parse_file`, stopping at the last good text otherwise (mechanism:
//!   `match`).
//! - Refuses a rewrite that does not parse by keeping the previous text
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Leaves every byte outside the edited ranges untouched; it never
//!   canonicalises formatting.
//! - Has no pass ceiling; the loop ends only when no binding is eligible or a
//!   candidate fails to parse.
//! - Does not validate types; parse success is the only check here.

/// Inline single-use bindings without reformatting the file.
///
/// # Errors
///
/// Returns `Err` when a preserve pass cannot parse the working text.
pub fn Fn(
	Source:&str,

	Options:&Options::Struct,
) -> Result::Type<Option<String>> {
	let (Rewritten, _) = Counted::Fn(Source, Options)?;

	Ok(Rewritten)
}

pub mod Counted;

#[cfg(test)]
mod Tests {
	/// The inlined text keeps the author's tabs and newlines.
	#[test]
	fn KeepsTheAuthorsFormatting() {
		assert_eq!(
			Fn(
				"fn f() {\n	let X = 5;\n	g(X);\n}\n",
				&Options::Struct::Default()
			)
			.expect("transform"),
			Some("fn f() {\n	g(5);\n}\n".to_string())
		);
	}

	/// A binding read in an `if` scrutinee is inlined there.
	#[test]
	fn InlinesIntoIfScrutinee() {
		assert_eq!(
			Fn(
				concat!(
					"fn f() {\n",
					"	let Flag = true;\n",
					"	if Flag {\n",
					"		return;\n",
					"	}\n",
					"}\n",
				),
				&Options::Struct::Default()
			)
			.expect("transform"),
			Some(
				concat!(
					"fn f() {\n",
					"	if true {\n",
					"		return;\n",
					"	}\n",
					"}\n",
				)
				.to_string()
			)
		);
	}

	/// A shorthand struct field becomes `Field: <init>`.
	#[test]
	fn ShorthandFieldGetsItsColon() {
		assert_eq!(
			Fn(
				concat!(
					"fn f() {\n",
					"	let Holes = 5;\n",
					"	Out.push(Type {\n",
					"		Holes,\n",
					"	});\n",
					"}\n",
				),
				&Options::Struct::Default()
			)
			.expect("transform"),
			Some(
				concat!(
					"fn f() {\n",
					"	Out.push(Type {\n",
					"		Holes: 5,\n",
					"	});\n",
					"}\n",
				)
				.to_string()
			)
		);
	}

	/// A reference initialiser used as a receiver is parenthesised.
	#[test]
	fn WrapsAReceiverOperand() {
		assert_eq!(
			Fn(
				concat!(
					"fn f() {\n",
					"	let X = &a;\n",
					"	X.to_string();\n",
					"}\n",
				),
				&Options::Struct::Default()
			)
			.expect("transform"),
			Some(
				concat!("fn f() {\n", "	(&a).to_string();\n", "}\n",)
					.to_string()
			)
		);
	}

	/// A private top-level `const` used once is inlined at its read.
	#[test]
	fn TopConstInlined() {
		assert_eq!(
			Fn("const N: usize = 5;\n\nfn f() {\n	g(N);\n}\n", &Options::Struct::Default()).expect("transform"),

			Some("\nfn f() {\n	g(({ let Eliminated: usize = 5; Eliminated }));\n}\n".to_string())
		);
	}

	/// A top-level `const` read twice is kept.
	#[test]
	fn TopConstUsedTwiceKept() {
		assert!(
			Fn(
				"const N: usize = 5;\n\nfn f() {\n	g(N);\n	h(N);\n}\n",
				&Options::Struct::Default()
			)
			.expect("transform")
			.is_none()
		);
	}

	/// A `pub` top-level const keeps its name.
	#[test]
	fn TopConstPublicKept() {
		assert!(
			Fn(
				"pub const N: usize = 5;\n\nfn f() {\n	g(N);\n}\n",
				&Options::Struct::Default()
			)
			.expect("transform")
			.is_none()
		);
	}

	/// A plain comment on the line above the binding keeps it.
	#[test]
	fn LeadingCommentKept() {
		assert!(
			Fn(
				"fn f() {\n	// why\n	let X = 5;\n	g(X);\n}\n",
				&Options::Struct::Default()
			)
			.expect("transform")
			.is_none()
		);
	}

	/// A comment inside the declaration outside the carried expression keeps
	/// the binding.
	#[test]
	fn DeclarationCommentKept() {
		assert!(
			Fn(
				"fn f() { let X /* note */ = 5; g(X); }",
				&Options::Struct::Default()
			)
			.expect("transform")
			.is_none()
		);
	}

	/// The comment guard is off when `InlineComments` is set and the comment
	/// block is carried to the use site.
	#[test]
	fn LeadingCommentInlinedWhenOptIn() {
		assert_eq!(
			Fn(
				"fn f() {\n	// why\n	let X = 5;\n	g(X);\n}\n",
				&Options::Struct {
					InlineComments:true,

					..Options::Struct::Default()
				}
			)
			.expect("transform"),
			Some("fn f() {\n	// why\n	g(5);\n}\n".to_string())
		);
	}

	/// A destructured inner binding shadows the outer one; the outer value is
	/// never spliced into the inner read.
	#[test]
	fn DestructuredShadowKept() {
		assert!(
			Fn(
				"fn f() { let X = 5; { let (X, Y) = pair(); g(X); h(Y); } }",
				&Options::Struct::Default()
			)
			.expect("transform")
			.is_none()
		);
	}

	/// A typed `mut` inner binding shadows the outer one; the outer value is
	/// never spliced into the inner read.
	#[test]
	fn TypedMutShadowKept() {
		assert!(
			Fn(
				"fn f() { let X = 5; { let mut X: i32 = 2; g(X); } }",
				&Options::Struct::Default()
			)
			.expect("transform")
			.is_none()
		);
	}

	/// An `if let` pattern binding the name shadows the outer binding in the
	/// then-branch, so the outer value is not spliced into that read.
	#[test]
	fn IfLetShadowKept() {
		assert!(
			Fn(
				"fn f() { let X = 5; if let Some(X) = opt() { g(X); } }",
				&Options::Struct::Default()
			)
			.expect("transform")
			.is_none()
		);
	}

	/// The scrutinee of an `if let` is evaluated in the outer scope, so a read
	/// there is still inlined.
	#[test]
	fn IfLetScrutineeInlined() {
		assert_eq!(
			Fn(
				"fn f() {\n	let X = 5;\n	if let Some(Y) = opt(X) {\n		g(Y);\n	}\n}\n",
				&Options::Struct::Default()
			)
			.expect("transform"),
			Some(
				"fn f() {\n	if let Some(Y) = opt(5) {\n		g(Y);\n	}\n}\n"
					.to_string()
			)
		);
	}

	/// A literal initialiser is never spliced into a `{X}` format capture.
	#[test]
	fn FormatCaptureLiteralKept() {
		assert!(
			Fn(
				r#"fn f() { let X = 5; println!("{X}"); }"#,
				&Options::Struct::Default()
			)
			.expect("transform")
			.is_none()
		);
	}

	use super::*;
}

use crate::Contract::{Options, Result};
