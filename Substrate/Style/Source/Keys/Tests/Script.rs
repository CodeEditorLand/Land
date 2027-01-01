//! # Style::Keys::Tests::Script: sort a `.ts` source with the test path
//!
//! ## Contract
//!
//! - `Fn(Source:&str) -> String` MUST sort the keys with a `.ts` test path.
//!
//! ## Limits
//!
//! - Test helper only.

/// Sort the keys of a script source with a `.ts` test path.
pub(super) fn Fn(Source:&str) -> String {

	super::super::Collect::Transform_TypeScript::Fn(
		Source,

		Path::new("Test.ts"),
	)
}

use std::path::Path;
