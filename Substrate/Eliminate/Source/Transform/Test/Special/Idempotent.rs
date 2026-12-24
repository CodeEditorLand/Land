//! # Eliminate::Transform::Test::Idempotent: A second run over already-inlined output reports no change.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

#[test]
fn Idempotent() {
	let ResolvedOptions = Options::Struct::Default();

	let First = crate::Transform::Apply::Run::Fn(
		r#"fn f() { let X = 5; g(X); }"#,
		&ResolvedOptions,
	)
	.unwrap()
	.expect("first pass should change");

	assert!(
		crate::Transform::Apply::Run::Fn(&First, &ResolvedOptions).unwrap().is_none(),
		"second pass must be a no-op:\n{}",
		First
	);
}
