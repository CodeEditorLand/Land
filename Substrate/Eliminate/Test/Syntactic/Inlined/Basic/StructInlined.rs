//! # Eliminate::Test::Syntactic::StructInlined: (11) A struct-literal initialiser is kept.

#[test]
fn Fn() {

	assert_eliminates(
		"fn f() { let Opts = MyOpts { a: 1, b: 2 }; call(Opts); }",

		"fn f() { call(MyOpts { a: 1, b: 2 }); }",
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
