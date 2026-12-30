//! # Eliminate::Transform::Test::FormatCapturePathInlined: A bare single-segment path initialiser is renamed inside a `{X}` format capture.

#[test]
fn FormatCapturePathInlined() {

	AssertEliminates(
		r#"fn f() {
			let X = Other;
			println!("{X}");
		}"#,
		r#"fn f() {
			println!("{Other}");
		}"#,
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
