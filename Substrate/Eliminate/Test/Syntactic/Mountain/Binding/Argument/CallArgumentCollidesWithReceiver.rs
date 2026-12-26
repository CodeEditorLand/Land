//! # Eliminate::Test::Syntactic::CallArgumentCollidesWithReceiver: Assert an impure binding spliced into a call argument that shares its free
//!
//! variable with the receiver is kept.

#[test]
fn Fn() {

	assert_unchanged(
		r#"fn f() {
            let X = Stack.is_empty();
            Stack.truncate(X);
        }"#,
	);
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
