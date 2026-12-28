//! # Eliminate::Transform::Test::LoopFieldReadKept: A field read whose base is used later is not moved into a loop: the loop
//!
//! may mutate its base.

#[test]
fn LoopFieldReadKept() {

	AssertUnchanged(
		r#"fn f() {
			let X = A.b;
			for item in &collection { process(item, X); }
			take(A);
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
