//! # Eliminate::Test::Syntactic::FieldPastEffectlessStmt: Assert a field read moves past an effect-free statement.

#[test]
fn Fn() {
	assert_eliminates(
		r#"fn f() {
            let X = A.b;
            let Y = 5;
            g(X);
        }"#,
		r#"fn f() {
            let Y = 5;
            g(A.b);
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
