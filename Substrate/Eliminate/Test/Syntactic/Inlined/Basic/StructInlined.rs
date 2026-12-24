//! # Eliminate::Test::Syntactic::StructInlined: (11) A struct-literal initialiser is kept.

#[test]
fn Fn() {
	assert_eliminates(
		"fn f() { let Opts = MyOpts { a: 1, b: 2 }; call(Opts); }",
		"fn f() { call(MyOpts { a: 1, b: 2 }); }",
	);
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
