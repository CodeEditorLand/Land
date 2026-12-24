//! # Eliminate::Transform::Test::LoopExprBindingKept: A binding read only inside a `loop` body is kept.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

#[test]
fn LoopExprBindingKept() {
	AssertUnchanged(
		r#"fn f() {
			let X = expensive();
			loop { process(X); break; }
		}"#,
	);
}
