//! # Eliminate::Transform::Test::Support::AssertUnchanged: Assert the inliner reports no change for `Input`.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;

pub fn Fn(Input:&str) {
	let ResolvedOptions = Options::Struct::Default();

	let Result =
		crate::Transform::Apply::Run::Fn(Input, &ResolvedOptions).expect("transform");

	assert!(
		Result.is_none(),
		"expected no change but got:\n{}",
		Result.unwrap()
	);
}
