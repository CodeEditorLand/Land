//! # Eliminate::Transform::Test::LoopExprBindingKept: A binding read only inside a `loop` body is kept.

#[test]
fn LoopExprBindingKept() {

	AssertUnchanged(
		r#"fn f() {
			let X = expensive();
			loop { process(X); break; }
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
