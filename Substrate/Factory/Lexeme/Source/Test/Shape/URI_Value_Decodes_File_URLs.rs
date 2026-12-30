//! # Lexeme::Test::Shape::URI_Value_Decodes_File_URLs: URI value shape
//!
//! ## Contract
//!
//! - `URI_Value` expands to one Rust expression that decodes `file://` URLs
//!   with `eq_ignore_ascii_case`, hex digits, `MAIN_SEPARATOR` and lossy UTF-8
//!   and without a literal `replace("file://")`.

#[test]
fn Fn() {

	let Out = Expand("URI_Value(Param)");

	assert!(
		syn::parse_str::<syn::Expr>(&Out).is_ok(),

		"URI_Value must expand to one Rust expression: {Out}"
	);

	assert!(!Out.contains("replace (\"file://\""), "{Out}");

	assert!(!Out.contains("replace(\"file://\""), "{Out}");

	assert!(Out.contains("eq_ignore_ascii_case"), "{Out}");

	assert!(Out.contains("to_digit (16)"), "{Out}");

	assert!(Out.contains("MAIN_SEPARATOR"), "{Out}");

	assert!(Out.contains("from_utf8_lossy"), "{Out}");
}

use crate::Test::Support::Expand::Fn as Expand;
