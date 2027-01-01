//! # Eliminate::Transform::Apply::Preserve: inlining without reformatting
//!
//! ## Contract
//!
//! - `Fn(Source:&str, Options:&Contract::Options::ContractOptionsRow) ->
//!   Contract::Result::ContractResultType<Option<String>>`: inline single-use
//!   bindings without reformatting the file; `Ok(None)` when nothing was
//!   inlined.
//! - `Counted::Fn(Source:&str, Options:&Contract::Options::ContractOptionsRow)
//!   -> Contract::Result::ContractResultType<(Option<String>, usize)>`: the
//!   same pass, paired with the number of bindings removed.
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
	Source: &str,

	Options: &Options::ContractOptionsRow,
) -> Result::ContractResultType<Option<String>> {
	let (Rewritten, _) = Counted::Fn(Source, Options)?;

	Ok(Rewritten)
}

pub mod Counted;

#[cfg(test)]
mod Tests {
	/// Inlining a single-use binding keeps the author's formatting, parses,
	/// and reaches a fixpoint on the second pass.
	#[test]
	fn Inline_Single_Use_Binding_While_Preserving_Author_Formatting_To_Fixpoint()
	 {
		let Source = "fn f() {\n\tlet X = 5;\n\tg(X);\n}\n";

		let Rewritten = Fn(Source, &Options::New::Fn())
			.expect("transform")
			.expect("inlined");

		assert!(Rewritten.contains("g(5)"));

		assert!(!Rewritten.contains("let X"));

		assert!(
			Rewritten.starts_with("fn f() {\n\t") && Rewritten.ends_with("}\n")
		);

		assert!(syn::parse_file(&Rewritten).is_ok());

		assert_eq!(
			Fn(&Rewritten, &Options::New::Fn()).expect("second pass"),
			None
		);
	}

	/// Control-flow scrutinees, shorthand fields, receiver operands and block
	/// constants are inlined with their required grouping, and the result
	/// parses.
	#[test]
	fn Inline_Into_Control_Flow_Shorthand_Fields_And_Receivers() {
		let Cases: &[(&str, &str, &str)] = &[
			(
				"fn f() {\n\tlet Flag = true;\n\tif Flag {\n\t\treturn;\n\t}\n}\n",
				"if true",
				"let Flag",
			),
			(
				"fn f() {\n\tlet Holes = 5;\n\tOut.push(Type {\n\t\tHoles,\n\t});\n}\n",
				"Holes: 5",
				"let Holes",
			),
			(
				"fn f() {\n\tlet X = &a;\n\tX.to_string();\n}\n",
				"(&a).to_string()",
				"let X",
			),
			(
				"const N: usize = 5;\n\nfn f() {\n\tg(N);\n}\n",
				"let Eliminated",
				"const N",
			),
			(
				"fn f() {\n\tlet X = 5;\n\tif let Some(Y) = opt(X) {\n\t\tg(Y);\n\t}\n}\n",
				"opt(5)",
				"let X",
			),
			(
				"fn Hex(N:u8) -> char { const DIGITS:&[u8;16] = b\"0123456789ABCDEF\"; DIGITS[(N&15) as usize] as char }",
				"({ let Eliminated: &[u8;16] = b\"0123456789ABCDEF\"; Eliminated })[(N&15) as usize]",
				"const DIGITS",
			),
		];

		for &(Source, Expected, Forbidden) in Cases {
			let Output = Fn(Source, &Options::New::Fn())
				.expect("transform")
				.expect("inlined");

			assert!(Output.contains(Expected), "missing {Expected}: {Output}");

			assert!(!Output.contains(Forbidden), "kept {Forbidden}: {Output}");

			assert!(syn::parse_file(&Output).is_ok());
		}
	}

	/// Bindings that cannot be moved or spliced are kept: public/multi-use
	/// declarations, comments, shadowed names, format captures, and impure
	/// reads moved past macro effects or assignment places.
	#[test]
	fn Keep_Bindings_That_Cannot_Be_Moved_Or_Spliced() {
		let Cases: &[&str] = &[
			"const N: usize = 5;\n\nfn f() {\n\tg(N);\n\th(N);\n}\n",
			"pub const N: usize = 5;\n\nfn f() {\n\tg(N);\n}\n",
			"fn f() {\n\t// why\n\tlet X = 5;\n\tg(X);\n}\n",
			"fn f() { let X /* note */ = 5; g(X); }",
			"fn f() { let X = 5; { let (X, Y) = pair(); g(X); h(Y); } }",
			"fn f() { let X = 5; { let mut X: i32 = 2; g(X); } }",
			"fn f() { let X = 5; if let Some(X) = opt() { g(X); } }",
			r#"fn f() { let X = 5; println!("{X}"); }"#,
			"fn f() { let Before = stats().0; assert!(post()); assert!(stats().0 >= Before + 1); }",
			"fn f() { let R = &Handle; assert!(consume(Handle)); g(R); }",
			"fn f() { let X = make(); g(X); if let Some(X) = X { h(X); } }",
			r#"fn f() { let Key = After.trim(); let Some(Value) = Values.get(Key) else { return Err(format!("{{{{{Key}}}}}")); }; }"#,
			"const S: &str = \"x\";\n\nfn f() -> String { g(S); format!(\"{S}\") }\n",
			"fn f() { let X = make(); assert_eq!(side(), X); }",
			"fn f() { let mut Data = vec![1u8]; let Last = Data.len() - 1; Data[Last] ^= 1; }",
		];

		for &Source in Cases {
			assert_eq!(
				Fn(Source, &Options::New::Fn()).expect("transform"),
				None,
				"{Source}"
			);
		}
	}

	/// The comment guard is off when `InlineComments` is set and the comment
	/// block is carried to the use site.
	#[test]
	fn Carry_Leading_Comment_To_Use_Site_When_Inline_Comments_Enabled() {
		let Source = "fn f() {\n\t// why\n\tlet X = 5;\n\tg(X);\n}\n";

		let Output = Fn(Source, &Options::New::With_Inline_Comments())
			.expect("transform")
			.expect("inlined");

		assert!(Output.contains("// why"));

		assert!(Output.contains("g(5)"));

		assert!(syn::parse_file(&Output).is_ok());
	}

	use super::*;
}

use crate::Contract::{Options, Result};
