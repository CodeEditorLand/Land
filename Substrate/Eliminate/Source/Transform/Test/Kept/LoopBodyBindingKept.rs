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

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
