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

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
