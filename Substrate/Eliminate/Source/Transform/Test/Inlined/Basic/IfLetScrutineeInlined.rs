//! # Eliminate::Transform::Test::IfLetScrutineeInlined: The scrutinee of an `if let` is evaluated in the outer scope, so a read there is inlined even when the pattern binds other names.

#[test]
fn IfLetScrutineeInlined() {

	AssertEliminates(
		r#"fn f() {
			let X = 5;
			if let Some(Y) = opt(X) {
				g(Y);
			}
		}"#,
		r#"fn f() {
			if let Some(Y) = opt(5) {
				g(Y);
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
