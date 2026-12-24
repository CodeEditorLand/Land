//! # Eliminate::Test::Syntactic::CallArgumentCollidesWithReceiver: Assert an impure binding spliced into a call argument that shares its free
//!
//! variable with the receiver is kept.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;

#[test]
fn Fn() {
	assert_unchanged(
		r#"fn f() {
            let X = Stack.is_empty();
            Stack.truncate(X);
        }"#,
	);
}
