//! # Eliminate::Test::Syntactic::RangeDoubleBoundKept: Assert a binding read in both range bounds is unchanged.

#[test]
fn Fn() {

	assert_unchanged(
		r#"fn find_free_port() -> u16 {
            let StartPort = 9000u16;
            for Port in StartPort..StartPort + 100 {
                if is_free(Port) { return Port; }
            }
            0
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
