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

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
