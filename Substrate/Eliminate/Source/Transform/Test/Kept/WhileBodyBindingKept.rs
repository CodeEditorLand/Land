//! # Eliminate::Transform::Test::WhileBodyBindingKept: A binding read only inside a `while` body is kept.

#[test]
fn WhileBodyBindingKept() {

	AssertUnchanged(
		r#"fn f() {
			let X = expensive();
			while cond { process(X); }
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
