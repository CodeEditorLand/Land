//! # Eliminate::Test::Syntactic::NestedScopeInlined: (19) Both inner and outer single-use bindings are eliminated: Inner in the
//!
//!      nested block, Outer in the outer scope.

#[test]
fn Fn() {

	assert_eliminates(
		r#"fn f() {
            let Outer = 99;
            {
                let Inner = 42;

                use_inner(Inner);
            }
            use_outer(Outer);
        }"#,
		r#"fn f() {
            { use_inner(42); }
            use_outer(99);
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
