//! # Eliminate::Test::Syntactic::SizeThresholdKept: (22) Initialiser exceeding `MaxSize` is kept.

#[test]
fn Fn() {

	assert!(
		Transform::Apply::Preserve::Fn(
			"fn f() { let X = a + b + c + d + e + f + g + h + i + j; \
			 use_x(X); }",
			&Options::Struct { MaxSize:5, ..Options::Struct::Default() }
		)
		.expect("transform")
		.is_none(),

		"oversized initialiser should not be inlined"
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
