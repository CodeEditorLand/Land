//! # Eliminate::Transform::Test::FormatCaptureLiteralKept: A literal initialiser cannot be spliced into a `{X}` format capture: `{5}` reads as a positional argument index.

#[test]
fn FormatCaptureLiteralKept() {

	AssertUnchanged(r#"fn f() { let X = 5; println!("{X}"); }"#);
}

use crate::{
	Contract::Options,
	Transform::Test::Support::{
		AssertEliminates::Fn as AssertEliminates,
		AssertUnchanged::Fn as AssertUnchanged,
		Normalise::Fn as Normalise,
		Transform::Fn as Transform,
	},
};
