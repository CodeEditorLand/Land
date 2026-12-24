//! # Eliminate::Test::Syntactic::QuoteInterpolationKept: Assert a binding interpolated in `quote!` is unchanged.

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
            let X = 1 + 2;
            let _ = quote! { #X };
        }"#,
	);
}
