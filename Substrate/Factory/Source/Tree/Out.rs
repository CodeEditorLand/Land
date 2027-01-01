//! # Factory::Tree::Out: expand a tree with no provider
//!
//! ## Contract
//!
//! - `Fn(<Authored>, <Out>, <Roots>) -> Result<Summary::TreeSummaryRow,
//!   String>`: expands an authored tree into an output tree, mirroring every
//!   file, with no build-time provider.
//! - `Roots` names the crate root files (`Library.rs`, `Main.rs`, ...): their
//!   leading inner attributes and inner doc comments are stripped because
//!   `include!` cannot introduce them; the crate's stub file carries them.
//!
//! ## Limits
//!
//! - Delegates to `OutWith::Fn` with `Provider::Empty::ProviderEmpty`.

/// Expand an authored tree into an output tree, mirroring every file.
///
/// `Roots` names the crate root files (`Library.rs`, `Main.rs`, ...): their
/// leading inner attributes and inner doc comments are stripped because
/// `include!` cannot introduce them; the crate's stub file carries them.
pub fn Fn(
	Authored: &Path,

	Out: &Path,

	Roots: &[&str],
) -> Result<super::Summary::TreeSummaryRow, String> {
	super::OutWith::Fn(Authored, Out, Roots, &Empty::ProviderEmpty)
}

use std::path::Path;

use crate::Provider::Empty;
