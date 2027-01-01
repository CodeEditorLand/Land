//! # Eliminate::Test::Integration::Support::CompileSupport::ScratchDir::New: Create a fresh scratch directory tagged with `Label`.

impl super::ScratchDirectory {

	pub fn New(Label:&str) -> Self {
		static Next:AtomicU64 = AtomicU64::new(0);

		let At = TestSupport::Scratch::Dir::Fn(
			"Maintain-eliminate",

			&format!("{}-{Label}", Next.fetch_add(1, Ordering::Relaxed)),
		);

		use std::sync::atomic::{AtomicU64, Ordering};

		Self(At)
	}
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	CompileSupport::{
		AssertEliminatesAndCompiles::Fn as assert_eliminates_and_compiles,
		AssertUnchangedAndCompiles::Fn as assert_unchanged_and_compiles,
		Compile::Fn as Compile,
	},
	TransformSupport::{
		AssertEliminates::Fn as assert_eliminates,
		AssertUnchanged::Fn as assert_unchanged,
		Norm::Fn as norm,
		Transform::Fn as transform,
		TransformWith::Fn as transform_with,
	},
};
