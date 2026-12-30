//! # Eliminate::Test::Syntactic::FieldReadNotMovedPastBaseMove: Assert a field read is not moved past a statement that moves the base:
//!
//! the read copies the field while leaving the base movable.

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

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
