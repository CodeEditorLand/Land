//! # Test::RegexOptions: bounded regex compilation with caller flags
//!
//! ## Contract
//!
//! - `With_Options::Fn` keeps `Compile::Fn`'s defaults when every flag is off.
//! - `Case_Insensitive`, `Multi_Line` and `Dot_Matches_New_Line` apply the
//!   JavaScript `i`, `m` and `s` semantics independently and together.
//! - An invalid pattern is refused with a non-empty message, never a panic.
//!
//! ## Limits
//!
//! - Pure compilation and matching; no filesystem or cache state is touched.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Hosted::Regex::Compile::{Options, With_Options};

#[test]
pub fn Fn() {

	let Default = Options::CompileOptionsRow::default();

	assert_eq!(Default, Options::CompileOptionsRow::New(false, false, false));

	let Anchored =
		With_Options::Fn("^b$", &Default).expect("default pattern compiles");

	assert!(!Anchored.is_match("B"));

	assert!(!Anchored.is_match("a\nb"));

	let Insensitive = Options::CompileOptionsRow::New(true, false, false);

	let Insensitive = With_Options::Fn("^b$", &Insensitive)
		.expect("case-insensitive compiles");

	assert!(Insensitive.is_match("B"));

	assert!(!Insensitive.is_match("a\nB"));

	let Multi = Options::CompileOptionsRow::New(false, true, false);

	let Multi = With_Options::Fn("^b$", &Multi).expect("multi-line compiles");

	assert!(Multi.is_match("a\nb"));

	assert!(!Multi.is_match("B"));

	let Dot = Options::CompileOptionsRow::New(false, false, true);

	let Dot = With_Options::Fn("a.b", &Dot).expect("dot-all compiles");

	assert!(Dot.is_match("a\nb"));

	assert!(
		!With_Options::Fn("a.b", &Default)
			.expect("plain compiles")
			.is_match("a\nb")
	);

	let All = Options::CompileOptionsRow::New(true, true, true);

	let All = With_Options::Fn("^a.b$", &All).expect("all flags compile");

	assert!(!All.is_match("A\nC"));

	assert!(All.is_match("A\nB"));

	assert!(With_Options::Fn("(", &Default).is_err());
}
