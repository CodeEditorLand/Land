//! # Eliminate::Transform::Test::LoopBodyBindingKept: A binding read only inside a `for` body must not be inlined: moving the
//!
//! initialiser into the loop would run it once per iteration.

#[test]
fn LoopBodyBindingKept() {

	AssertUnchanged(
		r#"fn f() {
			let X = expensive();
			for item in &collection { process(item, X); }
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
