//! # Eliminate::Transform::Test::Support::AssertUnchanged: Assert the inliner reports no change for `Input`.

pub fn Fn(Input:&str) {

	let ResolvedOptions = Options::Struct::Default();

	let Result = crate::Transform::Apply::Run::Fn(Input, &ResolvedOptions)
		.expect("transform");

	assert!(
		Result.is_none(),

		"expected no change but got:\n{}",

		Result.unwrap()
	);
}

use crate::{
	Contract::Options,
	Transform::Test::Support::{
		AssertEliminates::Fn as AssertEliminates,
		Normalise::Fn as Normalise,
		Transform::Fn as Transform,
	},
};
