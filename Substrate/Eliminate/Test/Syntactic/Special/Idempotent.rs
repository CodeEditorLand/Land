//! # Eliminate::Test::Syntactic::Idempotent: (25) Applying the transform twice produces the same output (idempotent).

#[test]
fn Fn() {
	let ResolvedOptions = Options::Struct::Default();

	let First = Transform::Apply::Preserve::Fn(
		r#"fn f() { let X = 5; g(X); }"#,
		&ResolvedOptions,
	)
	.unwrap()
	.expect("first pass should change");

	assert!(
		Transform::Apply::Preserve::Fn(&First, &ResolvedOptions).unwrap().is_none(),
		"second pass must be a no-op:\n{}",
		First
	);
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
