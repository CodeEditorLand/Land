//! # Eliminate::Test::Syntactic::ClosureIntoShapeCallKept: Assert a closure initialiser passed into a macro call is unchanged.

#[test]
fn Fn() {
	assert_unchanged(
		r#"fn f() {
            let F = |a, b| a + b;
            let _ = T!(Map(Items, F));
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
