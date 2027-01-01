//! # Eliminate::Test::Syntactic::MacroDoubleReferenceKept: (6) Identifier referenced inside a macro at a second site is kept.

#[test]
fn Fn() {

	assert_unchanged(
		r#"fn f() {
            let URI = "x";
            dev_log!("{}", URI);
            let _ = URL::parse(URI);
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
