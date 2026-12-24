//! # Eliminate::Test::Syntactic::AttributedLetInlinedWhenOptIn: `InlineComments = true` allows a binding with an attribute to be inlined.

#[test]
fn Fn() {
	assert_eq!(
		transform_with(
			r#"fn f() {
        #[allow(unused)]
        let X = 5;

        g(X);
    }"#,
			Options::Struct {
				InlineComments:true,
				..Options::Struct::Default()
			}
		),
		norm("fn f() { g(5); }")
	);
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
