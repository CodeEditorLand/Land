//! # Eliminate::Test::Syntactic::NegatedBoolGuardInlined: Assert a call initialiser guarded by `!` is unchanged.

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

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
