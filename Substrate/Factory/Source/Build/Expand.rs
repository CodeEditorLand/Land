//! # Factory::Build::Expand: build-script entry point without a provider
//!
//! ## Contract
//!
//! - `Fn(<Authored_Dir>, <Out_Directory>, <Roots>) ->
//!   Result<Tree::Summary::TreeSummaryRow, String>`: expands one crate's
//!   authored source directory into `$OUT_DIR/Factory` with no build-time
//!   provider.
//!
//! ## Limits
//!
//! - Delegates to `WithProvider::Fn` with `Provider::Empty::ProviderEmpty`.

/// Expand one crate's authored source directory into `$OUT_DIR/Factory`.
pub fn Fn(
	Authored_Dir: &str,

	Out_Directory: &str,

	Roots: &[&str],
) -> Result<Tree::Summary::TreeSummaryRow, String> {
	super::WithProvider::Fn(
		Authored_Dir,
		Out_Directory,
		Roots,
		&Empty::ProviderEmpty,
	)
}

use crate::{
	Provider::{Empty, Provider},
	Tree,
};
