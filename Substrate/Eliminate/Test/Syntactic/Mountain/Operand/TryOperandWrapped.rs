//! # Eliminate::Test::Syntactic::TryOperandWrapped: Assert an inlined reference operand is parenthesised under `?`.

#[test]
fn Fn() {
	assert_eliminates(
		r#"fn f() -> Result<i32, ()> {
            let X = &a;
            let _ = X?;
        }"#,
		r#"fn f() -> Result<i32, ()> {
            let _ = (&a)?;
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
