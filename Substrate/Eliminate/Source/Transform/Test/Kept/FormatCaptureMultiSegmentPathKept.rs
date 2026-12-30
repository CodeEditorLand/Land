//! # Eliminate::Transform::Test::FormatCaptureMultiSegmentPathKept: A multi-segment path cannot be spliced into a `{X}` format capture: `{a::B}` reads as an unknown named argument.

#[test]
fn FormatCaptureMultiSegmentPathKept() {

	AssertUnchanged(
		r#"fn f() { let X = std::f64::consts::PI; println!("{X}"); }"#,
	);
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
