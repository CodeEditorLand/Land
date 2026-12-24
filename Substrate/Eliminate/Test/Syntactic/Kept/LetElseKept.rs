//! # Eliminate::Test::Syntactic::LetElseKept: (24) `let ... = ... else { ... }` (diverging let) is kept.

#[test]
fn Fn() {
	assert_unchanged(
		r#"fn f() {
            let Ok(X) = foo() else { return; };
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
