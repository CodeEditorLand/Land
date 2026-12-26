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
		Transform::Apply::Preserve::Fn(&First, &ResolvedOptions)
			.unwrap()
			.is_none(),

		"second pass must be a no-op:\n{}",

		First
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
