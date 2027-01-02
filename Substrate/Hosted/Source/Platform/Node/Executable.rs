//! # Hosted::Platform::Node::Executable: the host Node binary in the vendored layout
//!
//! ## Contract
//!
//! - `Fn(Node_Root, Version) -> PathBuf`: `<Node_Root>/<Version>/bin/node` on
//!   Unix or `<Node_Root>/<Version>/node.exe` on Windows.
//!
//! ## Limits
//!
//! - Path construction only; it does not check that the binary exists.

/// The host Node executable under `Node_Root` for one version directory.
pub fn Fn(Node_Root: &Path, Version: &str) -> PathBuf {
	Node_Root.join(Version).join(if crate::Platform::Is_Windows::Const {
		"node.exe"
	} else {
		"bin/node"
	})
}

use std::path::{Path, PathBuf};
