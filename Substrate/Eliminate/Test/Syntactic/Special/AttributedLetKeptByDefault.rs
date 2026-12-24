//! # Eliminate::Test::Syntactic::AttributedLetKeptByDefault: `InlineComments = false` (default) keeps a binding with an attribute.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;

#[test]
fn Fn() {
	assert!(
		Transform::Apply::Preserve::Fn(
			r#"fn f() {
        #[allow(unused)]
        let X = 5;

        g(X);
    }"#,
			&Options::Struct::Default()
		)
		.unwrap()
		.is_none(),
		"attributed let should not be inlined by default"
	);
}
