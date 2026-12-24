//! # Eliminate::Test::Integration::Support::CompileSupport::ScratchDir::New: Create a fresh scratch directory tagged with `Label`.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::TransformSupport::Transform::Fn as transform;
use crate::Support::TransformSupport::TransformWith::Fn as transform_with;
use crate::Support::TransformSupport::Norm::Fn as norm;
use crate::Support::TransformSupport::AssertEliminates::Fn as assert_eliminates;
use crate::Support::TransformSupport::AssertUnchanged::Fn as assert_unchanged;
use crate::Support::CompileSupport::Compile::Fn as Compile;
use crate::Support::CompileSupport::AssertEliminatesAndCompiles::Fn as assert_eliminates_and_compiles;
use crate::Support::CompileSupport::AssertUnchangedAndCompiles::Fn as assert_unchanged_and_compiles;

impl super::Struct {
pub fn New(Label:&str) -> Self {
		use std::sync::atomic::{AtomicU64, Ordering};

		static Next:AtomicU64 = AtomicU64::new(0);

		let At = std::env::temp_dir().join(format!(
			"Maintain-eliminate-{}-{}-{}",
			std::process::id(),
			Next.fetch_add(1, Ordering::Relaxed),
			Label
		));

		let _ = std::fs::remove_dir_all(&At);

		std::fs::create_dir_all(&At).unwrap_or_else(|E| {
			panic!("create temp dir {}: {}", At.display(), E)
		});

		Self(At)
	}
}
