//! # Eliminate::Test::Syntactic::FieldReadNotMovedPastBaseMove: Assert a field read is not moved past a statement that moves the base:
//!
//! the read copies the field while leaving the base movable.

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
            let X = Options.CanPickMany;
            consume(Options);
            use_value(X);
        }"#,
	);
}
