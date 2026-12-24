//! # Eliminate::Test::Syntactic::ReceiverOperandWrapped: Assert an inlined reference operand is parenthesised as a method receiver.

#[test]
fn Fn() {
	assert_eliminates(
		r#"fn f() {
            let X = &a;
            let _ = X.to_string();
        }"#,
		r#"fn f() {
            let _ = (&a).to_string();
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
