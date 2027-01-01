//! # Eliminate::Transform::Test::IfLetElseInlined: The else-branch of an `if let` is outside the pattern binding's scope, so a read there still refers to the outer binding and is inlined.

#[test]
fn IfLetElseInlined() {

	AssertEliminates(
		r#"fn f() {
			let X = 5;
			if let Some(Y) = opt() {
				g(Y);
			} else {
				h(X);
			}
		}"#,
		r#"fn f() {
			if let Some(Y) = opt() {
				g(Y);
			} else {
				h(5);
			}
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
