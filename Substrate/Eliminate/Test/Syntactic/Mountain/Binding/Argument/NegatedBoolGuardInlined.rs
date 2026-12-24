//! # Eliminate::Test::Syntactic::NegatedBoolGuardInlined: Assert a call initialiser guarded by `!` is unchanged.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;

#[test]
fn Fn() {
	assert_eliminates(
		r#"fn f() {
            let IsKnown = ALLOWED.contains(&Scheme.as_str());
            if !IsKnown {
                return Err("unknown scheme".into());
            }
        }"#,
		r#"fn f() {
            if !ALLOWED.contains(&Scheme.as_str()) {
                return Err("unknown scheme".into());
            }
        }"#,
	);
}
