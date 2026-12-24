//! # Eliminate::Test::Syntactic::NonAdjacentLiteralInlined: Assert a literal binding is inlined across an intervening statement.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;

#[test]
fn Fn() {
	assert_eliminates(
		r#"fn f() {
            let X = 5;
            b();
            g(X);
        }"#,
		r#"fn f() {
            b();
            g(5);
        }"#,
	);
}
