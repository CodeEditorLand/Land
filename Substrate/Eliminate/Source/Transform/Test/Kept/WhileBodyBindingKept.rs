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

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
