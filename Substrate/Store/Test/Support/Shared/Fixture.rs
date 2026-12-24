//! # LibraryStore::Test::Support::Shared::Fixture: scratch directory with a seeded tree
//!
//! ## Contract
//!
//! - `Struct` holds the fixture root; `New`, `Store`, `Tree`, `Dir` and `File`
//!   create and address its scratch store, seeded `tree/` and files.
//! - `Drop` removes the fixture directory tree.
//!
//! ## Limits
//!
//! - Names are scoped by process id, not by uniqueness within one process;
//!   tests must pass distinct names to avoid sharing paths.

pub mod Dir;

pub mod File;

pub mod ImplDrop;

pub mod New;

pub mod Store;

pub mod Tree;

use std::path::PathBuf;

/// A scratch directory with a seeded `tree/` and a store path, removed when the
/// value drops: the shared shape the fixture-based tests used to repeat.
pub struct Struct {
	/// The fixture's scratch root directory; removed when the value drops.
	pub Root:PathBuf,
}
