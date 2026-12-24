//! # Eliminate::Test::Syntactic::ReferenceBinaryOperandWrapped: Assert an inlined reference operand is parenthesised under a binary
//!
//! operator.

#[test]
fn Fn() {
	assert_eliminates(
		r#"fn f() {
            let X = &a;
            let _ = Y * X;
        }"#,
		r#"fn f() {
            let _ = Y * (&a);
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
