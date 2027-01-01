//! # Factory::Test::Support::Expand_Only: expand one source with the shared lexicon
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> String` expands `<Source>` through `Expand::Entry::Fn`
//!   with the shared lexicon and no provider, panicking on refusal.

/// Expand one source with the shared lexicon and no provider.
pub fn Fn(Source: &str) -> String {
	Expand::Entry::Fn(Source, &[], "test.rs").expect("expansion")
}

use Factory::Expand;
