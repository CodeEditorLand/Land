//! # Eliminate::Test::Syntactic::ShorthandFieldBecomesExplicit: Assert an inlined shorthand struct field becomes an explicit
//!
//! `field: value`.

#[test]
fn Fn() {

	assert_eliminates(
		r#"fn f() {
            let Holes = 5;
            Out.push(Type { Holes });
        }"#,
		r#"fn f() {
            Out.push(Type { Holes: 5 });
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
