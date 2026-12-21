//! # Eliminate::Transform::Preserve: inlining without reformatting
//!
//! ## Contract
//!
//! - `Fn(Source:&str, Options:&Options::Struct) ->
//!   Result::Type<Option<String>>`: inline single-use bindings without
//!   reformatting the file; `Ok(None)` when nothing was inlined.
//! - `Counted(Source:&str, Options:&Options::Struct) ->
//!   Result::Type<(Option<String>, usize)>`: the same pass, paired with the
//!   number of bindings removed.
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

use crate::{Options, Result};
use super::PreservePass;

/// Inline single-use bindings without reformatting the file.
///
/// # Errors
///
/// Returns `Err` when a preserve pass cannot parse the working text.
pub fn Fn(
	Source:&str,

	Options:&Options::Struct,
) -> Result::Type<Option<String>> {
	let (Rewritten, _) = Counted(Source, Options)?;

	Ok(Rewritten)
}

/// Inline single-use bindings and report how many were removed.
///
/// # Errors
///
/// Returns `Err` when a preserve pass cannot parse the working text.
pub fn Counted(
	Source:&str,

	Options:&Options::Struct,
) -> Result::Type<(Option<String>, usize)> {
	let mut Working = Source.to_owned();

	let mut Inlined = 0usize;

	loop {
		match PreservePass::Fn(&Working, Options)? {
			Some(Next) => {
				// Validate the candidate: a rewrite that no longer parses is
				// never accepted, and the pass stops at the last good text.
				match syn::parse_file(&Next).is_ok() {
					true => {
						Working = Next;

						Inlined += 1;
					},

					false => break,
				}
			},

			None => break,
		}
	}

	match Inlined > 0 {
		true => Ok((Some(Working), Inlined)),

		false => Ok((None, 0)),
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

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
		let Input = concat!(
			"fn f() {\n",
			"	let Flag = true;\n",
			"	if Flag {\n",
			"		return;\n",
			"	}\n",
			"}\n",
		);

		let Expected = concat!(
			"fn f() {\n",
			"	if true {\n",
			"		return;\n",
			"	}\n",
			"}\n",
		);

		assert_eq!(
			Fn(Input, &Options::Struct::Default()).expect("transform"),
			Some(Expected.to_string())
		);
	}

	/// A shorthand struct field becomes `Field: <init>`.
	#[test]
	fn ShorthandFieldGetsItsColon() {
		let Input = concat!(
			"fn f() {\n",
			"	let Holes = 5;\n",
			"	Out.push(Type {\n",
			"		Holes,\n",
			"	});\n",
			"}\n",
		);

		let Expected = concat!(
			"fn f() {\n",
			"	Out.push(Type {\n",
			"		Holes: 5,\n",
			"	});\n",
			"}\n",
		);

		assert_eq!(
			Fn(Input, &Options::Struct::Default()).expect("transform"),
			Some(Expected.to_string())
		);
	}

	/// A reference initialiser used as a receiver is parenthesised.
	#[test]
	fn WrapsAReceiverOperand() {
		let Input = concat!(
			"fn f() {\n",
			"	let X = &a;\n",
			"	X.to_string();\n",
			"}\n",
		);

		let Expected = concat!("fn f() {\n", "	(&a).to_string();\n", "}\n",);

		assert_eq!(
			Fn(Input, &Options::Struct::Default()).expect("transform"),
			Some(Expected.to_string())
		);
	}

	/// A private top-level `const` used once is inlined at its read.
	#[test]
	fn TopConstInlined() {
		let Input = "const N: usize = 5;\n\nfn f() {\n	g(N);\n}\n";

		let Expected =
			"\nfn f() {\n	g({ let Eliminated: usize = 5; Eliminated });\n}\n";

		assert_eq!(
			Fn(Input, &Options::Struct::Default()).expect("transform"),
			Some(Expected.to_string())
		);
	}

	/// A top-level `const` read twice is kept.
	#[test]
	fn TopConstUsedTwiceKept() {
		let Input = "const N: usize = 5;\n\nfn f() {\n	g(N);\n	h(N);\n}\n";

		assert!(
			Fn(Input, &Options::Struct::Default())
				.expect("transform")
				.is_none()
		);
	}

	/// A `pub` top-level const keeps its name.
	#[test]
	fn TopConstPublicKept() {
		let Input = "pub const N: usize = 5;\n\nfn f() {\n	g(N);\n}\n";

		assert!(
			Fn(Input, &Options::Struct::Default())
				.expect("transform")
				.is_none()
		);
	}

	/// A plain comment on the line above the binding keeps it.
	#[test]
	fn LeadingCommentKept() {
		let Input = "fn f() {\n	// why\n	let X = 5;\n	g(X);\n}\n";

		assert!(
			Fn(Input, &Options::Struct::Default())
				.expect("transform")
				.is_none()
		);
	}

	/// A comment inside the declaration outside the carried expression keeps
	/// the binding.
	#[test]
	fn DeclarationCommentKept() {
		let Input = "fn f() { let X /* note */ = 5; g(X); }";

		assert!(
			Fn(Input, &Options::Struct::Default())
				.expect("transform")
				.is_none()
		);
	}

	/// The comment guard is off when `InlineComments` is set and the comment
	/// block is carried to the use site.
	#[test]
	fn LeadingCommentInlinedWhenOptIn() {
		let Input = "fn f() {\n	// why\n	let X = 5;\n	g(X);\n}\n";

		let Options = Options::Struct {
			InlineComments:true,

			..Options::Struct::Default()
		};

		assert_eq!(
			Fn(Input, &Options).expect("transform"),
			Some("fn f() {\n	// why\n	g(5);\n}\n".to_string())
		);
	}
}
