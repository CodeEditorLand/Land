//! # Eliminate::Test::Syntactic::NonAdjacentCallKept: Assert a call initialiser with an intervening statement is unchanged.

#[test]
fn Fn() {
	assert_unchanged(
		r#"fn f() {
            let X = a();
            b();
            g(X);
        }"#,
	);
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
