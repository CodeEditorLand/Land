//! # Eliminate::Test::Syntactic::LoopBodySingleUseInlined: Assert a single-use binding read in a loop body is inlined into the loop.

#[test]
fn Fn() {
	assert_eliminates(
		r#"fn f(v: &[i32]) {
            let Label = "item";
            for _ in v {
                g(Label);
            }
        }"#,
		r#"fn f(v: &[i32]) {
            for _ in v {
                g("item");
            }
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
