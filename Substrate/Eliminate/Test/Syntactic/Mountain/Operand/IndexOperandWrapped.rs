//! # Eliminate::Test::Syntactic::IndexOperandWrapped: Assert an inlined reference operand is parenthesised as an index base.

#[test]
fn Fn() {
	assert_eliminates(
		r#"fn f() {
            let X = &a;
            let _ = X[0];
        }"#,
		r#"fn f() {
            let _ = (&a)[0];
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
